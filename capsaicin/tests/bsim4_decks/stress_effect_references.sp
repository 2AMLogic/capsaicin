* BSIM4.5.0 stress effect (chapter 13): the length and product references of the stress factors
* (13.1.3, 13.1.5), `llodvth`, `wlodvth`, `llodku0` and `wlodku0`, away from 1 with a nonzero
* coefficient, at the nominal temperature. The oracle forms each factor as `1 + lk / Le^ll + wk / Wf^wl +
* pk / (Le^ll Wf^wl)`, with `Le = L + XL` the drawn length, `Wf = W / NF + XW + max(WLOD, 0)` the
* adjusted width of one finger, both in metres, and an exponent the card omits at zero, which
* leaves its coefficient undivided; a zero or a negative exponent is carried as written. The
* threshold factor is the base of every shift of the threshold, divided by the root of its square
* and `1e-9`, raised to `lodk2` and to `lodeta0` for the shifts of `k2` and `eta0`; the velocity
* factor has its own. Every stressed card (`x*`) is followed by its control (`y*`): the same card
* with each coefficient folded into exponent 1 at that geometry, `lk / Le^(ll - 1)` and
* `pk / (Le^(ll - 1) Wf^(wl - 1))`, which the law predicts prints the same operating point, and,
* where the card shifts the threshold, with `vth0`, `k2` and `eta0` moved by the law.
* `a`: the length reference of the threshold factor at 0.5, 2, 3, 0 and -1, at five lengths, with
* `xl`, on two and four fingers, beside the width term, with `delvto` and `m = 3`; `b`: the product
* term with each exponent away from 1 and both, on fingers, with `xw`, `wlod` and a negative
* `wlod`, beside the length term; `c`: the three terms together; `d`: the shifts of `k2` and
* `eta0` over the references; `e`: the velocity factor's length and product references, with
* `tku0`, on fingers, beside the width term and the threshold shift; `f`: p-channel cards at the
* mirrored biases; `g`: a card whose `tnom` is 25 C.
.temp 27.0
.model xa1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=0.0003 llodvth=0.5
.model xa2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0
.model xa3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-19 llodvth=3.0
.model xa4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=0.3 llodvth=0.0
.model xa5 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=300000.0 llodvth=-1.0
.model xa6 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0 xl=1e-07
.model xa7 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0
.model xa8 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0 wkvth0=0.0002 wlodvth=0.5
.model xa9 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0
.model xb1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=2.0 wlodvth=1.0 pkvth0=1e-18
.model xb2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=1.0 wlodvth=2.0 pkvth0=1e-18
.model xb3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=2.0 wlodvth=2.0 pkvth0=1e-24
.model xb4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=0.5 wlodvth=0.5 pkvth0=1e-06
.model xb5 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=0.0 wlodvth=2.0 pkvth0=1e-12
.model xb6 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=2.0 wlodvth=0.0 pkvth0=1e-12
.model xb7 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=-1.0 wlodvth=1.0 pkvth0=1.0
.model xb8 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=1.0 wlodvth=-1.0 pkvth0=1.0
.model xb9 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=2.0 wlodvth=2.0 pkvth0=1e-24
.model xb10 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=2.0 wlodvth=2.0 pkvth0=1e-24 xw=2e-07 wlod=5e-07
.model xb11 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=2.0 wlodvth=2.0 pkvth0=1e-24 wlod=-5e-07
.model xb12 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=1.5 wlodvth=0.5 pkvth0=3e-12
.model xb13 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0 wlodvth=1.0 pkvth0=1e-18
.model xb14 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=2.0 wlodvth=2.0 pkvth0=1e-22
.model xc1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0 wkvth0=0.0002 wlodvth=0.5 pkvth0=1e-18
.model xc2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=300000.0 llodvth=-1.0 wkvth0=100000.0 wlodvth=-1.0 pkvth0=100000000000.0
.model xc3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=0.0003 llodvth=0.5 wkvth0=0.0002 wlodvth=0.5 pkvth0=1e-12
.model xd1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.08 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0 wkvth0=2e-07 wlodvth=1.0 stk2=1e-09 lodk2=0.5 steta0=1e-09 lodeta0=2.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model xd2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.08 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 llodvth=2.0 wkvth0=2e-13 wlodvth=2.0 pkvth0=1e-24 stk2=1e-09 lodk2=0.0 steta0=-1e-09 lodeta0=-1.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model xd3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.08 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0 wkvth0=2e-13 wlodvth=2.0 pkvth0=1e-24 stk2=2e-09 steta0=2e-09 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model xe1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=0.0003 llodku0=0.5
.model xe2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-13 llodku0=2.0
.model xe3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=0.3 llodku0=0.0
.model xe4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=300000.0 llodku0=-1.0
.model xe5 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-13 llodku0=2.0 xl=1e-07
.model xe6 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=2.0 pku0=1e-18
.model xe7 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=2.0 llodku0=1.0 pku0=1e-18
.model xe8 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=2.0 llodku0=2.0 pku0=1e-24
.model xe9 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=0.5 llodku0=0.5 pku0=1e-06
.model xe10 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=0.5 lku0=3e-13 llodku0=2.0 wku0=0.0001 pku0=1e-18
.model xe11 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 tku0=0.01 lku0=3e-13 llodku0=2.0
.model xe12 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-13 llodku0=2.0
.model xe13 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=2.0 llodku0=2.0 pku0=1e-24
.model xe14 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 wkvth0=2e-07 wlodvth=1.0 ku0=1e-07 kvsat=1.0 lku0=3e-13 llodku0=2.0
.model xe15 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-13 llodku0=2.0
.model xf1 pmos vth0=-0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0 wlodvth=2.0 pkvth0=1e-24 ku0=1e-07 kvsat=1.0 wlodku0=2.0 lku0=3e-13 llodku0=2.0 pku0=1e-24
.model xf2 pmos vth0=-0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.08 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0 wkvth0=2e-07 wlodvth=1.0 stk2=1e-09 steta0=1e-09 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model xg1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=9.8e-09 lkvth0=3e-13 llodvth=2.0 ku0=1e-07 kvsat=1.0 lku0=3e-13 llodku0=2.0 tnom=25.0
.model ya1_1 nmos vth0=0.30668240541828773 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.161895003862225e-07 llodvth=1.0
.model ya1_2 nmos vth0=0.3067748888558137 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=2.1213203435596422e-07 llodvth=1.0
.model ya1_3 nmos vth0=0.3040424639061173 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=4.2426406871192844e-07 llodvth=1.0
.model ya1_4 nmos vth0=0.3017954753407426 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6.708203932499368e-07 llodvth=1.0
.model ya1_5 nmos vth0=0.3067748888558137 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=2.1213203435596422e-07 llodvth=1.0
.model ya2_1 nmos vth0=0.3008273423999769 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=2e-06 llodvth=1.0
.model ya2_2 nmos vth0=0.30438601398556087 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-07 llodvth=1.0
.model ya2_3 nmos vth0=0.3057435897418904 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya2_4 nmos vth0=0.30201221703099745 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-08 llodvth=1.0
.model ya2_5 nmos vth0=0.30438601398556087 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-07 llodvth=1.0
.model ya2_6 nmos vth0=0.3057435897418904 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya2_7 nmos vth0=0.30455813953291155 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.5e-07 llodvth=1.0
.model ya3_1 nmos vth0=0.30283800904965097 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.2e-06 llodvth=1.0
.model ya3_2 nmos vth0=0.3057435897418904 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya3_3 nmos vth0=0.30472289156407123 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=7.5e-08 llodvth=1.0
.model ya4_1 nmos vth0=0.3091219803047608 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=4.5e-08 llodvth=1.0
.model ya4_2 nmos vth0=0.3057435897418904 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya4_3 nmos vth0=0.3015664335659701 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.5000000000000002e-06 llodvth=1.0
.model ya5_1 nmos vth0=0.3113479180806391 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6.75e-09 llodvth=1.0
.model ya5_2 nmos vth0=0.30839063544833273 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=7.5e-08 llodvth=1.0
.model ya5_3 nmos vth0=0.3057435897418904 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya5_4 nmos vth0=0.3008145454544803 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=7.500000000000001e-06 llodvth=1.0
.model ya5_5 nmos vth0=0.3057435897418904 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya6_1 nmos vth0=0.3020445817930209 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.2e-06 llodvth=1.0 xl=1e-07
.model ya6_2 nmos vth0=0.3052632167824338 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=5e-07 llodvth=1.0 xl=1e-07
.model ya6_3 nmos vth0=0.3059832229561364 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=2.727272727272727e-07 llodvth=1.0 xl=1e-07
.model ya6_4 nmos vth0=0.3045878980871609 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.4285714285714287e-07 llodvth=1.0 xl=1e-07
.model ya6_5 nmos vth0=0.3059832229561364 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=2.727272727272727e-07 llodvth=1.0 xl=1e-07
.model ya7_1 nmos vth0=0.30287179487094523 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya7_2 nmos vth0=0.3009273504270761 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya7_3 nmos vth0=0.30287179487094523 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya7_4 nmos vth0=0.30306324786234157 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya7_5 nmos vth0=0.30287179487094523 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya8_1 nmos vth0=0.3040205128201638 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-07 llodvth=1.0 wkvth0=0.0002 wlodvth=0.5
.model ya8_2 nmos vth0=0.3042634484599479 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-07 llodvth=1.0 wkvth0=0.0002 wlodvth=0.5
.model ya8_3 nmos vth0=0.30497777777667157 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=0.0002 wlodvth=0.5
.model ya8_4 nmos vth0=0.30547712526706033 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=0.0002 wlodvth=0.5
.model ya9_1 nmos vth0=0.3057435897418904 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya9_2 nmos vth0=0.3057435897418904 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0
.model ya9_3 nmos vth0=0.30438601398556087 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-07 llodvth=1.0
.model yb1_1 nmos vth0=0.3019298461538075 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=2.0000000000000004e-12
.model yb1_2 nmos vth0=0.3053606837598565 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=2.0000000000000004e-12
.model yb1_3 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1.0000000000000002e-12
.model yb1_4 nmos vth0=0.3046666666645503 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=5.000000000000001e-13
.model yb1_5 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1.0000000000000002e-12
.model yb2_1 nmos vth0=0.3032164102562316 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1.0000000000000002e-12
.model yb2_2 nmos vth0=0.30893447293064297 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=2e-13
.model yb2_3 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1.0000000000000002e-12
.model yb2_4 nmos vth0=0.30480392156631875 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=2e-13
.model yb2_5 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1.0000000000000002e-12
.model yb3_1 nmos vth0=0.3019298461538075 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=2e-12
.model yb3_2 nmos vth0=0.30831830238417696 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=3.999999999999999e-13
.model yb3_3 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1e-12
.model yb3_4 nmos vth0=0.3048514851461369 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=9.999999999999998e-14
.model yb3_5 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1e-12
.model yb4_1 nmos vth0=0.30331061171284085 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=3.8729833462074163e-13
.model yb4_2 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1e-12
.model yb4_3 nmos vth0=0.30567277705066753 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=3.1622776601683794e-12
.model yb4_4 nmos vth0=0.3017840595188222 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=7.071067811865476e-12
.model yb4_5 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1e-12
.model yb5_1 nmos vth0=0.3048246153840123 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=5e-13
.model yb5_2 nmos vth0=0.30927810650458665 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1e-13
.model yb5_3 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1e-12
.model yb6_1 nmos vth0=0.3019298461538075 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=2e-12
.model yb6_2 nmos vth0=0.3019298461538075 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1.0000000000000003e-11
.model yb6_3 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1e-12
.model yb7_1 nmos vth0=0.306432820511391 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=2.4999999999999994e-13
.model yb7_2 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=9.999999999999998e-13
.model yb7_3 nmos vth0=0.30349999999910715 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=3.999999999999999e-12
.model yb7_4 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=9.999999999999998e-13
.model yb8_1 nmos vth0=0.3032164102562316 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=9.999999999999998e-13
.model yb8_2 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=9.999999999999998e-13
.model yb8_3 nmos vth0=0.3013999999999428 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=2.5000000000000004e-11
.model yb8_4 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=9.999999999999998e-13
.model yb9_1 nmos vth0=0.3035897435880841 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1.9999999999999996e-13
.model yb9_2 nmos vth0=0.3005266457678294 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=3.999999999999999e-13
.model yb9_3 nmos vth0=0.30298666666571095 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=5e-13
.model yb10_1 nmos vth0=0.30740201460080185 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=9.345794392523364e-14 xw=2e-07 wlod=5e-07
.model yb10_2 nmos vth0=0.3055472150798744 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=5.882352941176471e-13 xw=2e-07 wlod=5e-07
.model yb10_3 nmos vth0=0.30932349084524874 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1.8691588785046727e-13 xw=2e-07 wlod=5e-07
.model yb11_1 nmos vth0=0.30739273927030386 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=9.999999999999998e-14 wlod=-5e-07
.model yb11_2 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1e-12 wlod=-5e-07
.model yb12_1 nmos vth0=0.30022527781958136 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=7.745966692414835e-12
.model yb12_2 nmos vth0=0.30186666666660833 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=3e-12
.model yb12_3 nmos vth0=0.30383164707839044 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=9.48683298050514e-12
.model yb12_4 nmos vth0=0.3018770874810876 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=4.2426406871192855e-12
.model yb13_1 nmos vth0=0.30155632754340406 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-07 llodvth=1.0 wlodvth=1.0 pkvth0=2.0000000000000004e-12
.model yb13_2 nmos vth0=0.30324637681128735 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wlodvth=1.0 pkvth0=1.0000000000000002e-12
.model yb13_3 nmos vth0=0.3036981132064939 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.5e-07 llodvth=1.0 wlodvth=1.0 pkvth0=5.000000000000001e-13
.model yb13_4 nmos vth0=0.30324637681128735 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wlodvth=1.0 pkvth0=1.0000000000000002e-12
.model yb14_1 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1e-11
.model yb14_2 nmos vth0=0.3037333333328667 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=1e-11
.model yb14_3 nmos vth0=0.3039199999987456 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wlodvth=1.0 pkvth0=5e-12
.model yc1_1 nmos vth0=0.3040138231149733 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-07 llodvth=1.0 wkvth0=2.0000000000000002e-07 wlodvth=1.0 pkvth0=2e-15
.model yc1_2 nmos vth0=0.30537212802905445 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=4.47213595499958e-07 wlodvth=1.0 pkvth0=2.2360679774997902e-15
.model yc1_3 nmos vth0=0.3054758550502571 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=6.324555320336759e-07 wlodvth=1.0 pkvth0=3.1622776601683802e-15
.model yc1_4 nmos vth0=0.3042076175082633 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.5e-07 llodvth=1.0 wkvth0=4.47213595499958e-07 wlodvth=1.0 pkvth0=1.1180339887498951e-15
.model yc1_5 nmos vth0=0.30497446146902707 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=2.0000000000000002e-07 wlodvth=1.0 pkvth0=1e-15
.model yc1_6 nmos vth0=0.30268606401452725 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=4.47213595499958e-07 wlodvth=1.0 pkvth0=2.2360679774997902e-15
.model yc2_1 nmos vth0=0.30742248520490456 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=7.5e-08 llodvth=1.0 wkvth0=9.999999999999998e-08 wlodvth=1.0 pkvth0=2.4999999999999994e-14
.model yc2_2 nmos vth0=0.30497777777667157 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=9.999999999999998e-08 wlodvth=1.0 pkvth0=9.999999999999998e-14
.model yc2_3 nmos vth0=0.3015806451612081 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.2e-06 llodvth=1.0 wkvth0=2.5000000000000006e-06 wlodvth=1.0 pkvth0=1e-11
.model yc2_4 nmos vth0=0.30497777777667157 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=9.999999999999998e-08 wlodvth=1.0 pkvth0=9.999999999999998e-14
.model yc3_1 nmos vth0=0.30600556006024393 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.161895003862225e-07 llodvth=1.0 wkvth0=2.0000000000000002e-07 wlodvth=1.0 pkvth0=3.872983346207417e-19
.model yc3_2 nmos vth0=0.30497777445815527 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=2.0000000000000002e-07 wlodvth=1.0 pkvth0=1e-18
.model yc3_3 nmos vth0=0.3054771239965492 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=6.324555320336759e-07 wlodvth=1.0 pkvth0=3.1622776601683795e-18
.model yd1_1 nmos vth0=0.3056565656549424 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0006631529749741757 lpe0=0.0 k3=0.0 eta0=0.08043727316429493 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=2e-07 wlodvth=1.0 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yd1_2 nmos vth0=0.3027860696509655 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0003290927335089845 lpe0=0.0 k3=0.0 eta0=0.08021215882197606 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=2e-07 wlodvth=1.0 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yd1_3 nmos vth0=0.3044748858428828 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.00047781848246787015 lpe0=0.0 k3=0.0 eta0=0.08041700548327432 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.5e-07 llodvth=1.0 wkvth0=2e-07 wlodvth=1.0 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yd1_4 nmos vth0=0.3019068559253557 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0007417788088884847 lpe0=0.0 k3=0.0 eta0=0.08001338833499358 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=2e-06 llodvth=1.0 wkvth0=2e-07 wlodvth=1.0 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yd1_5 nmos vth0=0.3056565656549424 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0006631529749741757 lpe0=0.0 k3=0.0 eta0=0.08043727316429493 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=2e-07 wlodvth=1.0 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yd1_6 nmos vth0=0.3027860696509655 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0003290927335089845 lpe0=0.0 k3=0.0 eta0=0.08021215882197606 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=2e-07 wlodvth=1.0 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yd2_1 nmos vth0=0.3018556213017408 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.000984615384615385 lpe0=0.0 k3=0.0 eta0=0.07487999999990533 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wkvth0=2.0000000000000002e-07 wlodvth=1.0 pkvth0=2e-12 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yd2_2 nmos vth0=0.3073781291136574 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0007619047619047618 lpe0=0.0 k3=0.0 eta0=0.07922895238057595 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wkvth0=2e-08 wlodvth=1.0 pkvth0=9.999999999999998e-14 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yd2_3 nmos vth0=0.3033939393935888 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0007619047619047618 lpe0=0.0 k3=0.0 eta0=0.07832380952363636 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 llodvth=1.0 wkvth0=2.0000000000000002e-07 wlodvth=1.0 pkvth0=1e-12 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yd3_1 nmos vth0=0.305691056908916 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0011614401854930653 lpe0=0.0 k3=0.0 eta0=0.08116144018549307 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=2e-08 wlodvth=1.0 pkvth0=9.999999999999998e-14 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yd3_2 nmos vth0=0.305691056908916 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0011614401854930653 lpe0=0.0 k3=0.0 eta0=0.08116144018549307 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=2e-08 wlodvth=1.0 pkvth0=9.999999999999998e-14 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model ye1_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=1.161895003862225e-07 llodku0=1.0
.model ye1_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=2.1213203435596422e-07 llodku0=1.0
.model ye1_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye1_4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=6.708203932499368e-07 llodku0=1.0
.model ye1_5 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye1_6 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye2_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=2e-06 llodku0=1.0
.model ye2_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=6e-07 llodku0=1.0
.model ye2_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye2_4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=6e-08 llodku0=1.0
.model ye2_5 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=2e-06 llodku0=1.0
.model ye2_6 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye3_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=4.5e-08 llodku0=1.0
.model ye3_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye3_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=1.5000000000000002e-06 llodku0=1.0
.model ye4_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=6.75e-09 llodku0=1.0
.model ye4_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=7.5e-08 llodku0=1.0
.model ye4_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye4_4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=7.500000000000001e-06 llodku0=1.0
.model ye5_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=1.2e-06 llodku0=1.0 xl=1e-07
.model ye5_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=5e-07 llodku0=1.0 xl=1e-07
.model ye5_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=2.727272727272727e-07 llodku0=1.0 xl=1e-07
.model ye5_4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=1.4285714285714287e-07 llodku0=1.0 xl=1e-07
.model ye6_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=2.0000000000000004e-12
.model ye6_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=2.0000000000000004e-12
.model ye6_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=1.0000000000000002e-12
.model ye6_4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=5.000000000000001e-13
.model ye7_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=1.0000000000000002e-12
.model ye7_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=2e-13
.model ye7_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=1.0000000000000002e-12
.model ye7_4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=2e-13
.model ye8_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=2e-12
.model ye8_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=3.999999999999999e-13
.model ye8_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=1e-12
.model ye8_4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=9.999999999999998e-14
.model ye9_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=3.8729833462074163e-13
.model ye9_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=1e-12
.model ye9_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=3.1622776601683794e-12
.model ye9_4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=7.071067811865476e-12
.model ye10_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 lku0=6e-07 llodku0=1.0 wku0=1.0000000000000001e-07 pku0=2e-15
.model ye10_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 lku0=3e-07 llodku0=1.0 wku0=3.1622776601683797e-07 pku0=3.1622776601683802e-15
.model ye10_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 lku0=3e-07 llodku0=1.0 wku0=1.0000000000000001e-07 pku0=1e-15
.model ye11_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 tku0=0.01 lku0=6e-07 llodku0=1.0
.model ye11_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 tku0=0.01 lku0=3e-07 llodku0=1.0
.model ye11_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 tku0=0.01 lku0=6e-08 llodku0=1.0
.model ye11_4 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 tku0=0.01 lku0=3e-07 llodku0=1.0
.model ye12_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye12_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye12_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye13_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=1.9999999999999996e-13
.model ye13_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 wlodku0=1.0 llodku0=1.0 pku0=5e-13
.model ye14_1 nmos vth0=0.3116260533274494 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 wkvth0=2e-07 wlodvth=1.0 ku0=1e-07 kvsat=1.0 lku0=2e-06 llodku0=1.0
.model ye14_2 nmos vth0=0.30946003016136614 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 wkvth0=2e-07 wlodvth=1.0 ku0=1e-07 kvsat=1.0 lku0=6e-07 llodku0=1.0
.model ye14_3 nmos vth0=0.3073202614343905 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 wkvth0=2e-07 wlodvth=1.0 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye14_4 nmos vth0=0.30946003016136614 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 wkvth0=2e-07 wlodvth=1.0 ku0=1e-07 kvsat=1.0 lku0=6e-07 llodku0=1.0
.model ye15_1 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye15_2 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0
.model ye15_3 nmos vth0=0.3 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 ku0=1e-07 kvsat=1.0 lku0=1.5e-07 llodku0=1.0
.model yf1_1 pmos vth0=-0.2984436724565959 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-07 llodvth=1.0 wlodvth=1.0 pkvth0=2e-12 ku0=1e-07 kvsat=1.0 wlodku0=1.0 lku0=6e-07 llodku0=1.0 pku0=2e-12
.model yf1_2 pmos vth0=-0.2967536231887126 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wlodvth=1.0 pkvth0=1e-12 ku0=1e-07 kvsat=1.0 wlodku0=1.0 lku0=3e-07 llodku0=1.0 pku0=1e-12
.model yf1_3 pmos vth0=-0.29430025445458685 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wlodvth=1.0 pkvth0=9.999999999999998e-14 ku0=1e-07 kvsat=1.0 wlodku0=1.0 lku0=3e-07 llodku0=1.0 pku0=9.999999999999998e-14
.model yf1_4 pmos vth0=-0.295452436196854 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.5e-07 llodvth=1.0 wlodvth=1.0 pkvth0=4.999999999999999e-14 ku0=1e-07 kvsat=1.0 wlodku0=1.0 lku0=1.5e-07 llodku0=1.0 pku0=4.999999999999999e-14
.model yf1_5 pmos vth0=-0.2967536231887126 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wlodvth=1.0 pkvth0=1e-12 ku0=1e-07 kvsat=1.0 wlodku0=1.0 lku0=3e-07 llodku0=1.0 pku0=1e-12
.model yf2_1 pmos vth0=-0.2972139303490345 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.00028429282152709067 lpe0=0.0 k3=0.0 eta0=0.08028429282152709 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=2e-07 wlodvth=1.0 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yf2_2 pmos vth0=-0.2956534996539406 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0004435204434754474 lpe0=0.0 k3=0.0 eta0=0.08044352044347546 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-07 llodvth=1.0 wkvth0=2e-07 wlodvth=1.0 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yf2_3 pmos vth0=-0.29434343434505755 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0005772005770349433 lpe0=0.0 k3=0.0 eta0=0.08057720057703495 etab=0.05 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 wkvth0=2e-07 wlodvth=1.0 stk2=0.0 steta0=0.0 ku0=-2.7e-08 kvsat=0.2 wlodku0=1.0
.model yg1_1 nmos vth0=0.30438601398556087 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=6e-07 llodvth=1.0 ku0=1e-07 kvsat=1.0 lku0=6e-07 llodku0=1.0 tnom=25.0
.model yg1_2 nmos vth0=0.3057435897418904 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0 tnom=25.0
.model yg1_3 nmos vth0=0.30455813953291155 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=1.5e-07 llodvth=1.0 ku0=1e-07 kvsat=1.0 lku0=1.5e-07 llodku0=1.0 tnom=25.0
.model yg1_4 nmos vth0=0.3057435897418904 vfb=-0.7701697147159039 level=54 version=4.5 toxe=4e-09 toxm=4e-09 toxp=4e-09 u0=0.04 k1=0.275 k2=0.0 lpe0=0.0 k3=0.0 eta0=0.0 etab=0.0 dvt0=0.0 dvt0w=0.0 ua=0.0 ub=0.0 up=0.0 rdsw=0.0 rdswmin=0.0 rsh=0.0 prwg=0.0 prwb=0.0 a0=1.0 ags=0.0 b0=0.0 b1=0.0 keta=0.0 pclm=1e-06 pdiblc1=0.0 pdiblc2=0.0 alpha0=0.0 a1=0.0 a2=1.0 delta=0.01 pscbe1=100000000.0 pscbe2=0.0 vsat=100000.0 saref=3e-06 sbref=3e-06 kvth0=0.0 lkvth0=3e-07 llodvth=1.0 ku0=1e-07 kvsat=1.0 lku0=3e-07 llodku0=1.0 tnom=25.0
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[id] @m69[gm] @m69[gds] @m69[gmbs] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[id] @m70[gm] @m70[gds] @m70[gmbs] @m71[vth] @m71[vgsteff] @m71[vdsat] @m71[vdseff] @m71[id] @m71[gm] @m71[gds] @m71[gmbs] @m72[vth] @m72[vgsteff] @m72[vdsat] @m72[vdseff] @m72[id] @m72[gm] @m72[gds] @m72[gmbs] @m73[vth] @m73[vgsteff] @m73[vdsat] @m73[vdseff] @m73[id] @m73[gm] @m73[gds] @m73[gmbs] @m74[vth] @m74[vgsteff] @m74[vdsat] @m74[vdseff] @m74[id] @m74[gm] @m74[gds] @m74[gmbs] @m75[vth] @m75[vgsteff] @m75[vdsat] @m75[vdseff] @m75[id] @m75[gm] @m75[gds] @m75[gmbs] @m76[vth] @m76[vgsteff] @m76[vdsat] @m76[vdseff] @m76[id] @m76[gm] @m76[gds] @m76[gmbs] @m77[vth] @m77[vgsteff] @m77[vdsat] @m77[vdseff] @m77[id] @m77[gm] @m77[gds] @m77[gmbs] @m78[vth] @m78[vgsteff] @m78[vdsat] @m78[vdseff] @m78[id] @m78[gm] @m78[gds] @m78[gmbs] @m79[vth] @m79[vgsteff] @m79[vdsat] @m79[vdseff] @m79[id] @m79[gm] @m79[gds] @m79[gmbs] @m80[vth] @m80[vgsteff] @m80[vdsat] @m80[vdseff] @m80[id] @m80[gm] @m80[gds] @m80[gmbs] @m81[vth] @m81[vgsteff] @m81[vdsat] @m81[vdseff] @m81[id] @m81[gm] @m81[gds] @m81[gmbs] @m82[vth] @m82[vgsteff] @m82[vdsat] @m82[vdseff] @m82[id] @m82[gm] @m82[gds] @m82[gmbs] @m83[vth] @m83[vgsteff] @m83[vdsat] @m83[vdseff] @m83[id] @m83[gm] @m83[gds] @m83[gmbs] @m84[vth] @m84[vgsteff] @m84[vdsat] @m84[vdseff] @m84[id] @m84[gm] @m84[gds] @m84[gmbs] @m85[vth] @m85[vgsteff] @m85[vdsat] @m85[vdseff] @m85[id] @m85[gm] @m85[gds] @m85[gmbs] @m86[vth] @m86[vgsteff] @m86[vdsat] @m86[vdseff] @m86[id] @m86[gm] @m86[gds] @m86[gmbs] @m87[vth] @m87[vgsteff] @m87[vdsat] @m87[vdseff] @m87[id] @m87[gm] @m87[gds] @m87[gmbs] @m88[vth] @m88[vgsteff] @m88[vdsat] @m88[vdseff] @m88[id] @m88[gm] @m88[gds] @m88[gmbs] @m89[vth] @m89[vgsteff] @m89[vdsat] @m89[vdseff] @m89[id] @m89[gm] @m89[gds] @m89[gmbs] @m90[vth] @m90[vgsteff] @m90[vdsat] @m90[vdseff] @m90[id] @m90[gm] @m90[gds] @m90[gmbs] @m91[vth] @m91[vgsteff] @m91[vdsat] @m91[vdseff] @m91[id] @m91[gm] @m91[gds] @m91[gmbs] @m92[vth] @m92[vgsteff] @m92[vdsat] @m92[vdseff] @m92[id] @m92[gm] @m92[gds] @m92[gmbs] @m93[vth] @m93[vgsteff] @m93[vdsat] @m93[vdseff] @m93[id] @m93[gm] @m93[gds] @m93[gmbs] @m94[vth] @m94[vgsteff] @m94[vdsat] @m94[vdseff] @m94[id] @m94[gm] @m94[gds] @m94[gmbs] @m95[vth] @m95[vgsteff] @m95[vdsat] @m95[vdseff] @m95[id] @m95[gm] @m95[gds] @m95[gmbs] @m96[vth] @m96[vgsteff] @m96[vdsat] @m96[vdseff] @m96[id] @m96[gm] @m96[gds] @m96[gmbs] @m97[vth] @m97[vgsteff] @m97[vdsat] @m97[vdseff] @m97[id] @m97[gm] @m97[gds] @m97[gmbs] @m98[vth] @m98[vgsteff] @m98[vdsat] @m98[vdseff] @m98[id] @m98[gm] @m98[gds] @m98[gmbs] @m99[vth] @m99[vgsteff] @m99[vdsat] @m99[vdseff] @m99[id] @m99[gm] @m99[gds] @m99[gmbs] @m100[vth] @m100[vgsteff] @m100[vdsat] @m100[vdseff] @m100[id] @m100[gm] @m100[gds] @m100[gmbs] @m101[vth] @m101[vgsteff] @m101[vdsat] @m101[vdseff] @m101[id] @m101[gm] @m101[gds] @m101[gmbs] @m102[vth] @m102[vgsteff] @m102[vdsat] @m102[vdseff] @m102[id] @m102[gm] @m102[gds] @m102[gmbs] @m103[vth] @m103[vgsteff] @m103[vdsat] @m103[vdseff] @m103[id] @m103[gm] @m103[gds] @m103[gmbs] @m104[vth] @m104[vgsteff] @m104[vdsat] @m104[vdseff] @m104[id] @m104[gm] @m104[gds] @m104[gmbs] @m105[vth] @m105[vgsteff] @m105[vdsat] @m105[vdseff] @m105[id] @m105[gm] @m105[gds] @m105[gmbs] @m106[vth] @m106[vgsteff] @m106[vdsat] @m106[vdseff] @m106[id] @m106[gm] @m106[gds] @m106[gmbs] @m107[vth] @m107[vgsteff] @m107[vdsat] @m107[vdseff] @m107[id] @m107[gm] @m107[gds] @m107[gmbs] @m108[vth] @m108[vgsteff] @m108[vdsat] @m108[vdseff] @m108[id] @m108[gm] @m108[gds] @m108[gmbs] @m109[vth] @m109[vgsteff] @m109[vdsat] @m109[vdseff] @m109[id] @m109[gm] @m109[gds] @m109[gmbs] @m110[vth] @m110[vgsteff] @m110[vdsat] @m110[vdseff] @m110[id] @m110[gm] @m110[gds] @m110[gmbs] @m111[vth] @m111[vgsteff] @m111[vdsat] @m111[vdseff] @m111[id] @m111[gm] @m111[gds] @m111[gmbs] @m112[vth] @m112[vgsteff] @m112[vdsat] @m112[vdseff] @m112[id] @m112[gm] @m112[gds] @m112[gmbs] @m113[vth] @m113[vgsteff] @m113[vdsat] @m113[vdseff] @m113[id] @m113[gm] @m113[gds] @m113[gmbs] @m114[vth] @m114[vgsteff] @m114[vdsat] @m114[vdseff] @m114[id] @m114[gm] @m114[gds] @m114[gmbs] @m115[vth] @m115[vgsteff] @m115[vdsat] @m115[vdseff] @m115[id] @m115[gm] @m115[gds] @m115[gmbs] @m116[vth] @m116[vgsteff] @m116[vdsat] @m116[vdseff] @m116[id] @m116[gm] @m116[gds] @m116[gmbs] @m117[vth] @m117[vgsteff] @m117[vdsat] @m117[vdseff] @m117[id] @m117[gm] @m117[gds] @m117[gmbs] @m118[vth] @m118[vgsteff] @m118[vdsat] @m118[vdseff] @m118[id] @m118[gm] @m118[gds] @m118[gmbs] @m119[vth] @m119[vgsteff] @m119[vdsat] @m119[vdseff] @m119[id] @m119[gm] @m119[gds] @m119[gmbs] @m120[vth] @m120[vgsteff] @m120[vdsat] @m120[vdseff] @m120[id] @m120[gm] @m120[gds] @m120[gmbs] @m121[vth] @m121[vgsteff] @m121[vdsat] @m121[vdseff] @m121[id] @m121[gm] @m121[gds] @m121[gmbs] @m122[vth] @m122[vgsteff] @m122[vdsat] @m122[vdseff] @m122[id] @m122[gm] @m122[gds] @m122[gmbs] @m123[vth] @m123[vgsteff] @m123[vdsat] @m123[vdseff] @m123[id] @m123[gm] @m123[gds] @m123[gmbs] @m124[vth] @m124[vgsteff] @m124[vdsat] @m124[vdseff] @m124[id] @m124[gm] @m124[gds] @m124[gmbs] @m125[vth] @m125[vgsteff] @m125[vdsat] @m125[vdseff] @m125[id] @m125[gm] @m125[gds] @m125[gmbs] @m126[vth] @m126[vgsteff] @m126[vdsat] @m126[vdseff] @m126[id] @m126[gm] @m126[gds] @m126[gmbs] @m127[vth] @m127[vgsteff] @m127[vdsat] @m127[vdseff] @m127[id] @m127[gm] @m127[gds] @m127[gmbs] @m128[vth] @m128[vgsteff] @m128[vdsat] @m128[vdseff] @m128[id] @m128[gm] @m128[gds] @m128[gmbs] @m129[vth] @m129[vgsteff] @m129[vdsat] @m129[vdseff] @m129[id] @m129[gm] @m129[gds] @m129[gmbs] @m130[vth] @m130[vgsteff] @m130[vdsat] @m130[vdseff] @m130[id] @m130[gm] @m130[gds] @m130[gmbs] @m131[vth] @m131[vgsteff] @m131[vdsat] @m131[vdseff] @m131[id] @m131[gm] @m131[gds] @m131[gmbs] @m132[vth] @m132[vgsteff] @m132[vdsat] @m132[vdseff] @m132[id] @m132[gm] @m132[gds] @m132[gmbs] @m133[vth] @m133[vgsteff] @m133[vdsat] @m133[vdseff] @m133[id] @m133[gm] @m133[gds] @m133[gmbs] @m134[vth] @m134[vgsteff] @m134[vdsat] @m134[vdseff] @m134[id] @m134[gm] @m134[gds] @m134[gmbs] @m135[vth] @m135[vgsteff] @m135[vdsat] @m135[vdseff] @m135[id] @m135[gm] @m135[gds] @m135[gmbs] @m136[vth] @m136[vgsteff] @m136[vdsat] @m136[vdseff] @m136[id] @m136[gm] @m136[gds] @m136[gmbs] @m137[vth] @m137[vgsteff] @m137[vdsat] @m137[vdseff] @m137[id] @m137[gm] @m137[gds] @m137[gmbs] @m138[vth] @m138[vgsteff] @m138[vdsat] @m138[vdseff] @m138[id] @m138[gm] @m138[gds] @m138[gmbs] @m139[vth] @m139[vgsteff] @m139[vdsat] @m139[vdseff] @m139[id] @m139[gm] @m139[gds] @m139[gmbs] @m140[vth] @m140[vgsteff] @m140[vdsat] @m140[vdseff] @m140[id] @m140[gm] @m140[gds] @m140[gmbs] @m141[vth] @m141[vgsteff] @m141[vdsat] @m141[vdseff] @m141[id] @m141[gm] @m141[gds] @m141[gmbs] @m142[vth] @m142[vgsteff] @m142[vdsat] @m142[vdseff] @m142[id] @m142[gm] @m142[gds] @m142[gmbs] @m143[vth] @m143[vgsteff] @m143[vdsat] @m143[vdseff] @m143[id] @m143[gm] @m143[gds] @m143[gmbs] @m144[vth] @m144[vgsteff] @m144[vdsat] @m144[vdseff] @m144[id] @m144[gm] @m144[gds] @m144[gmbs] @m145[vth] @m145[vgsteff] @m145[vdsat] @m145[vdseff] @m145[id] @m145[gm] @m145[gds] @m145[gmbs] @m146[vth] @m146[vgsteff] @m146[vdsat] @m146[vdseff] @m146[id] @m146[gm] @m146[gds] @m146[gmbs] @m147[vth] @m147[vgsteff] @m147[vdsat] @m147[vdseff] @m147[id] @m147[gm] @m147[gds] @m147[gmbs] @m148[vth] @m148[vgsteff] @m148[vdsat] @m148[vdseff] @m148[id] @m148[gm] @m148[gds] @m148[gmbs] @m149[vth] @m149[vgsteff] @m149[vdsat] @m149[vdseff] @m149[id] @m149[gm] @m149[gds] @m149[gmbs] @m150[vth] @m150[vgsteff] @m150[vdsat] @m150[vdseff] @m150[id] @m150[gm] @m150[gds] @m150[gmbs] @m151[vth] @m151[vgsteff] @m151[vdsat] @m151[vdseff] @m151[id] @m151[gm] @m151[gds] @m151[gmbs] @m152[vth] @m152[vgsteff] @m152[vdsat] @m152[vdseff] @m152[id] @m152[gm] @m152[gds] @m152[gmbs] @m153[vth] @m153[vgsteff] @m153[vdsat] @m153[vdseff] @m153[id] @m153[gm] @m153[gds] @m153[gmbs] @m154[vth] @m154[vgsteff] @m154[vdsat] @m154[vdseff] @m154[id] @m154[gm] @m154[gds] @m154[gmbs] @m155[vth] @m155[vgsteff] @m155[vdsat] @m155[vdseff] @m155[id] @m155[gm] @m155[gds] @m155[gmbs] @m156[vth] @m156[vgsteff] @m156[vdsat] @m156[vdseff] @m156[id] @m156[gm] @m156[gds] @m156[gmbs] @m157[vth] @m157[vgsteff] @m157[vdsat] @m157[vdseff] @m157[id] @m157[gm] @m157[gds] @m157[gmbs] @m158[vth] @m158[vgsteff] @m158[vdsat] @m158[vdseff] @m158[id] @m158[gm] @m158[gds] @m158[gmbs] @m159[vth] @m159[vgsteff] @m159[vdsat] @m159[vdseff] @m159[id] @m159[gm] @m159[gds] @m159[gmbs] @m160[vth] @m160[vgsteff] @m160[vdsat] @m160[vdseff] @m160[id] @m160[gm] @m160[gds] @m160[gmbs] @m161[vth] @m161[vgsteff] @m161[vdsat] @m161[vdseff] @m161[id] @m161[gm] @m161[gds] @m161[gmbs] @m162[vth] @m162[vgsteff] @m162[vdsat] @m162[vdseff] @m162[id] @m162[gm] @m162[gds] @m162[gmbs] @m163[vth] @m163[vgsteff] @m163[vdsat] @m163[vdseff] @m163[id] @m163[gm] @m163[gds] @m163[gmbs] @m164[vth] @m164[vgsteff] @m164[vdsat] @m164[vdseff] @m164[id] @m164[gm] @m164[gds] @m164[gmbs] @m165[vth] @m165[vgsteff] @m165[vdsat] @m165[vdseff] @m165[id] @m165[gm] @m165[gds] @m165[gmbs] @m166[vth] @m166[vgsteff] @m166[vdsat] @m166[vdseff] @m166[id] @m166[gm] @m166[gds] @m166[gmbs] @m167[vth] @m167[vgsteff] @m167[vdsat] @m167[vdseff] @m167[id] @m167[gm] @m167[gds] @m167[gmbs] @m168[vth] @m168[vgsteff] @m168[vdsat] @m168[vdseff] @m168[id] @m168[gm] @m168[gds] @m168[gmbs] @m169[vth] @m169[vgsteff] @m169[vdsat] @m169[vdseff] @m169[id] @m169[gm] @m169[gds] @m169[gmbs] @m170[vth] @m170[vgsteff] @m170[vdsat] @m170[vdseff] @m170[id] @m170[gm] @m170[gds] @m170[gmbs] @m171[vth] @m171[vgsteff] @m171[vdsat] @m171[vdseff] @m171[id] @m171[gm] @m171[gds] @m171[gmbs] @m172[vth] @m172[vgsteff] @m172[vdsat] @m172[vdseff] @m172[id] @m172[gm] @m172[gds] @m172[gmbs] @m173[vth] @m173[vgsteff] @m173[vdsat] @m173[vdseff] @m173[id] @m173[gm] @m173[gds] @m173[gmbs] @m174[vth] @m174[vgsteff] @m174[vdsat] @m174[vdseff] @m174[id] @m174[gm] @m174[gds] @m174[gmbs] @m175[vth] @m175[vgsteff] @m175[vdsat] @m175[vdseff] @m175[id] @m175[gm] @m175[gds] @m175[gmbs] @m176[vth] @m176[vgsteff] @m176[vdsat] @m176[vdseff] @m176[id] @m176[gm] @m176[gds] @m176[gmbs] @m177[vth] @m177[vgsteff] @m177[vdsat] @m177[vdseff] @m177[id] @m177[gm] @m177[gds] @m177[gmbs] @m178[vth] @m178[vgsteff] @m178[vdsat] @m178[vdseff] @m178[id] @m178[gm] @m178[gds] @m178[gmbs] @m179[vth] @m179[vgsteff] @m179[vdsat] @m179[vdseff] @m179[id] @m179[gm] @m179[gds] @m179[gmbs] @m180[vth] @m180[vgsteff] @m180[vdsat] @m180[vdseff] @m180[id] @m180[gm] @m180[gds] @m180[gmbs] @m181[vth] @m181[vgsteff] @m181[vdsat] @m181[vdseff] @m181[id] @m181[gm] @m181[gds] @m181[gmbs] @m182[vth] @m182[vgsteff] @m182[vdsat] @m182[vdseff] @m182[id] @m182[gm] @m182[gds] @m182[gmbs] @m183[vth] @m183[vgsteff] @m183[vdsat] @m183[vdseff] @m183[id] @m183[gm] @m183[gds] @m183[gmbs] @m184[vth] @m184[vgsteff] @m184[vdsat] @m184[vdseff] @m184[id] @m184[gm] @m184[gds] @m184[gmbs] @m185[vth] @m185[vgsteff] @m185[vdsat] @m185[vdseff] @m185[id] @m185[gm] @m185[gds] @m185[gmbs] @m186[vth] @m186[vgsteff] @m186[vdsat] @m186[vdseff] @m186[id] @m186[gm] @m186[gds] @m186[gmbs] @m187[vth] @m187[vgsteff] @m187[vdsat] @m187[vdseff] @m187[id] @m187[gm] @m187[gds] @m187[gmbs] @m188[vth] @m188[vgsteff] @m188[vdsat] @m188[vdseff] @m188[id] @m188[gm] @m188[gds] @m188[gmbs] @m189[vth] @m189[vgsteff] @m189[vdsat] @m189[vdseff] @m189[id] @m189[gm] @m189[gds] @m189[gmbs] @m190[vth] @m190[vgsteff] @m190[vdsat] @m190[vdseff] @m190[id] @m190[gm] @m190[gds] @m190[gmbs] @m191[vth] @m191[vgsteff] @m191[vdsat] @m191[vdseff] @m191[id] @m191[gm] @m191[gds] @m191[gmbs] @m192[vth] @m192[vgsteff] @m192[vdsat] @m192[vdseff] @m192[id] @m192[gm] @m192[gds] @m192[gmbs] @m193[vth] @m193[vgsteff] @m193[vdsat] @m193[vdseff] @m193[id] @m193[gm] @m193[gds] @m193[gmbs] @m194[vth] @m194[vgsteff] @m194[vdsat] @m194[vdseff] @m194[id] @m194[gm] @m194[gds] @m194[gmbs] @m195[vth] @m195[vgsteff] @m195[vdsat] @m195[vdseff] @m195[id] @m195[gm] @m195[gds] @m195[gmbs] @m196[vth] @m196[vgsteff] @m196[vdsat] @m196[vdseff] @m196[id] @m196[gm] @m196[gds] @m196[gmbs] @m197[vth] @m197[vgsteff] @m197[vdsat] @m197[vdseff] @m197[id] @m197[gm] @m197[gds] @m197[gmbs] @m198[vth] @m198[vgsteff] @m198[vdsat] @m198[vdseff] @m198[id] @m198[gm] @m198[gds] @m198[gmbs] @m199[vth] @m199[vgsteff] @m199[vdsat] @m199[vdseff] @m199[id] @m199[gm] @m199[gds] @m199[gmbs] @m200[vth] @m200[vgsteff] @m200[vdsat] @m200[vdseff] @m200[id] @m200[gm] @m200[gds] @m200[gmbs] @m201[vth] @m201[vgsteff] @m201[vdsat] @m201[vdseff] @m201[id] @m201[gm] @m201[gds] @m201[gmbs] @m202[vth] @m202[vgsteff] @m202[vdsat] @m202[vdseff] @m202[id] @m202[gm] @m202[gds] @m202[gmbs] @m203[vth] @m203[vgsteff] @m203[vdsat] @m203[vdseff] @m203[id] @m203[gm] @m203[gds] @m203[gmbs] @m204[vth] @m204[vgsteff] @m204[vdsat] @m204[vdseff] @m204[id] @m204[gm] @m204[gds] @m204[gmbs] @m205[vth] @m205[vgsteff] @m205[vdsat] @m205[vdseff] @m205[id] @m205[gm] @m205[gds] @m205[gmbs] @m206[vth] @m206[vgsteff] @m206[vdsat] @m206[vdseff] @m206[id] @m206[gm] @m206[gds] @m206[gmbs] @m207[vth] @m207[vgsteff] @m207[vdsat] @m207[vdseff] @m207[id] @m207[gm] @m207[gds] @m207[gmbs] @m208[vth] @m208[vgsteff] @m208[vdsat] @m208[vdseff] @m208[id] @m208[gm] @m208[gds] @m208[gmbs] @m209[vth] @m209[vgsteff] @m209[vdsat] @m209[vdseff] @m209[id] @m209[gm] @m209[gds] @m209[gmbs] @m210[vth] @m210[vgsteff] @m210[vdsat] @m210[vdseff] @m210[id] @m210[gm] @m210[gds] @m210[gmbs] @m211[vth] @m211[vgsteff] @m211[vdsat] @m211[vdseff] @m211[id] @m211[gm] @m211[gds] @m211[gmbs] @m212[vth] @m212[vgsteff] @m212[vdsat] @m212[vdseff] @m212[id] @m212[gm] @m212[gds] @m212[gmbs] @m213[vth] @m213[vgsteff] @m213[vdsat] @m213[vdseff] @m213[id] @m213[gm] @m213[gds] @m213[gmbs] @m214[vth] @m214[vgsteff] @m214[vdsat] @m214[vdseff] @m214[id] @m214[gm] @m214[gds] @m214[gmbs] @m215[vth] @m215[vgsteff] @m215[vdsat] @m215[vdseff] @m215[id] @m215[gm] @m215[gds] @m215[gmbs] @m216[vth] @m216[vgsteff] @m216[vdsat] @m216[vdseff] @m216[id] @m216[gm] @m216[gds] @m216[gmbs] @m217[vth] @m217[vgsteff] @m217[vdsat] @m217[vdseff] @m217[id] @m217[gm] @m217[gds] @m217[gmbs] @m218[vth] @m218[vgsteff] @m218[vdsat] @m218[vdseff] @m218[id] @m218[gm] @m218[gds] @m218[gmbs] @m219[vth] @m219[vgsteff] @m219[vdsat] @m219[vdseff] @m219[id] @m219[gm] @m219[gds] @m219[gmbs] @m220[vth] @m220[vgsteff] @m220[vdsat] @m220[vdseff] @m220[id] @m220[gm] @m220[gds] @m220[gmbs] @m221[vth] @m221[vgsteff] @m221[vdsat] @m221[vdseff] @m221[id] @m221[gm] @m221[gds] @m221[gmbs] @m222[vth] @m222[vgsteff] @m222[vdsat] @m222[vdseff] @m222[id] @m222[gm] @m222[gds] @m222[gmbs] @m223[vth] @m223[vgsteff] @m223[vdsat] @m223[vdseff] @m223[id] @m223[gm] @m223[gds] @m223[gmbs] @m224[vth] @m224[vgsteff] @m224[vdsat] @m224[vdseff] @m224[id] @m224[gm] @m224[gds] @m224[gmbs] @m225[vth] @m225[vgsteff] @m225[vdsat] @m225[vdseff] @m225[id] @m225[gm] @m225[gds] @m225[gmbs] @m226[vth] @m226[vgsteff] @m226[vdsat] @m226[vdseff] @m226[id] @m226[gm] @m226[gds] @m226[gmbs] @m227[vth] @m227[vgsteff] @m227[vdsat] @m227[vdseff] @m227[id] @m227[gm] @m227[gds] @m227[gmbs] @m228[vth] @m228[vgsteff] @m228[vdsat] @m228[vdseff] @m228[id] @m228[gm] @m228[gds] @m228[gmbs] @m229[vth] @m229[vgsteff] @m229[vdsat] @m229[vdseff] @m229[id] @m229[gm] @m229[gds] @m229[gmbs] @m230[vth] @m230[vgsteff] @m230[vdsat] @m230[vdseff] @m230[id] @m230[gm] @m230[gds] @m230[gmbs] @m231[vth] @m231[vgsteff] @m231[vdsat] @m231[vdseff] @m231[id] @m231[gm] @m231[gds] @m231[gmbs] @m232[vth] @m232[vgsteff] @m232[vdsat] @m232[vdseff] @m232[id] @m232[gm] @m232[gds] @m232[gmbs] @m233[vth] @m233[vgsteff] @m233[vdsat] @m233[vdseff] @m233[id] @m233[gm] @m233[gds] @m233[gmbs] @m234[vth] @m234[vgsteff] @m234[vdsat] @m234[vdseff] @m234[id] @m234[gm] @m234[gds] @m234[gmbs] @m235[vth] @m235[vgsteff] @m235[vdsat] @m235[vdseff] @m235[id] @m235[gm] @m235[gds] @m235[gmbs] @m236[vth] @m236[vgsteff] @m236[vdsat] @m236[vdseff] @m236[id] @m236[gm] @m236[gds] @m236[gmbs] @m237[vth] @m237[vgsteff] @m237[vdsat] @m237[vdseff] @m237[id] @m237[gm] @m237[gds] @m237[gmbs] @m238[vth] @m238[vgsteff] @m238[vdsat] @m238[vdseff] @m238[id] @m238[gm] @m238[gds] @m238[gmbs] @m239[vth] @m239[vgsteff] @m239[vdsat] @m239[vdseff] @m239[id] @m239[gm] @m239[gds] @m239[gmbs] @m240[vth] @m240[vgsteff] @m240[vdsat] @m240[vdseff] @m240[id] @m240[gm] @m240[gds] @m240[gmbs] @m241[vth] @m241[vgsteff] @m241[vdsat] @m241[vdseff] @m241[id] @m241[gm] @m241[gds] @m241[gmbs] @m242[vth] @m242[vgsteff] @m242[vdsat] @m242[vdseff] @m242[id] @m242[gm] @m242[gds] @m242[gmbs] @m243[vth] @m243[vgsteff] @m243[vdsat] @m243[vdseff] @m243[id] @m243[gm] @m243[gds] @m243[gmbs] @m244[vth] @m244[vgsteff] @m244[vdsat] @m244[vdseff] @m244[id] @m244[gm] @m244[gds] @m244[gmbs] @m245[vth] @m245[vgsteff] @m245[vdsat] @m245[vdseff] @m245[id] @m245[gm] @m245[gds] @m245[gmbs] @m246[vth] @m246[vgsteff] @m246[vdsat] @m246[vdseff] @m246[id] @m246[gm] @m246[gds] @m246[gmbs] @m247[vth] @m247[vgsteff] @m247[vdsat] @m247[vdseff] @m247[id] @m247[gm] @m247[gds] @m247[gmbs] @m248[vth] @m248[vgsteff] @m248[vdsat] @m248[vdseff] @m248[id] @m248[gm] @m248[gds] @m248[gmbs] @m249[vth] @m249[vgsteff] @m249[vdsat] @m249[vdseff] @m249[id] @m249[gm] @m249[gds] @m249[gmbs] @m250[vth] @m250[vgsteff] @m250[vdsat] @m250[vdseff] @m250[id] @m250[gm] @m250[gds] @m250[gmbs] @m251[vth] @m251[vgsteff] @m251[vdsat] @m251[vdseff] @m251[id] @m251[gm] @m251[gds] @m251[gmbs] @m252[vth] @m252[vgsteff] @m252[vdsat] @m252[vdseff] @m252[id] @m252[gm] @m252[gds] @m252[gmbs] @m253[vth] @m253[vgsteff] @m253[vdsat] @m253[vdseff] @m253[id] @m253[gm] @m253[gds] @m253[gmbs] @m254[vth] @m254[vgsteff] @m254[vdsat] @m254[vdseff] @m254[id] @m254[gm] @m254[gds] @m254[gmbs] @m255[vth] @m255[vgsteff] @m255[vdsat] @m255[vdseff] @m255[id] @m255[gm] @m255[gds] @m255[gmbs] @m256[vth] @m256[vgsteff] @m256[vdsat] @m256[vdseff] @m256[id] @m256[gm] @m256[gds] @m256[gmbs] @m257[vth] @m257[vgsteff] @m257[vdsat] @m257[vdseff] @m257[id] @m257[gm] @m257[gds] @m257[gmbs] @m258[vth] @m258[vgsteff] @m258[vdsat] @m258[vdseff] @m258[id] @m258[gm] @m258[gds] @m258[gmbs] @m259[vth] @m259[vgsteff] @m259[vdsat] @m259[vdseff] @m259[id] @m259[gm] @m259[gds] @m259[gmbs] @m260[vth] @m260[vgsteff] @m260[vdsat] @m260[vdseff] @m260[id] @m260[gm] @m260[gds] @m260[gmbs] @m261[vth] @m261[vgsteff] @m261[vdsat] @m261[vdseff] @m261[id] @m261[gm] @m261[gds] @m261[gmbs] @m262[vth] @m262[vgsteff] @m262[vdsat] @m262[vdseff] @m262[id] @m262[gm] @m262[gds] @m262[gmbs] @m263[vth] @m263[vgsteff] @m263[vdsat] @m263[vdseff] @m263[id] @m263[gm] @m263[gds] @m263[gmbs] @m264[vth] @m264[vgsteff] @m264[vdsat] @m264[vdseff] @m264[id] @m264[gm] @m264[gds] @m264[gmbs] @m265[vth] @m265[vgsteff] @m265[vdsat] @m265[vdseff] @m265[id] @m265[gm] @m265[gds] @m265[gmbs] @m266[vth] @m266[vgsteff] @m266[vdsat] @m266[vdseff] @m266[id] @m266[gm] @m266[gds] @m266[gmbs] @m267[vth] @m267[vgsteff] @m267[vdsat] @m267[vdseff] @m267[id] @m267[gm] @m267[gds] @m267[gmbs] @m268[vth] @m268[vgsteff] @m268[vdsat] @m268[vdseff] @m268[id] @m268[gm] @m268[gds] @m268[gmbs] @m269[vth] @m269[vgsteff] @m269[vdsat] @m269[vdseff] @m269[id] @m269[gm] @m269[gds] @m269[gmbs] @m270[vth] @m270[vgsteff] @m270[vdsat] @m270[vdseff] @m270[id] @m270[gm] @m270[gds] @m270[gmbs] @m271[vth] @m271[vgsteff] @m271[vdsat] @m271[vdseff] @m271[id] @m271[gm] @m271[gds] @m271[gmbs] @m272[vth] @m272[vgsteff] @m272[vdsat] @m272[vdseff] @m272[id] @m272[gm] @m272[gds] @m272[gmbs] @m273[vth] @m273[vgsteff] @m273[vdsat] @m273[vdseff] @m273[id] @m273[gm] @m273[gds] @m273[gmbs] @m274[vth] @m274[vgsteff] @m274[vdsat] @m274[vdseff] @m274[id] @m274[gm] @m274[gds] @m274[gmbs] @m275[vth] @m275[vgsteff] @m275[vdsat] @m275[vdseff] @m275[id] @m275[gm] @m275[gds] @m275[gmbs] @m276[vth] @m276[vgsteff] @m276[vdsat] @m276[vdseff] @m276[id] @m276[gm] @m276[gds] @m276[gmbs] @m277[vth] @m277[vgsteff] @m277[vdsat] @m277[vdseff] @m277[id] @m277[gm] @m277[gds] @m277[gmbs] @m278[vth] @m278[vgsteff] @m278[vdsat] @m278[vdseff] @m278[id] @m278[gm] @m278[gds] @m278[gmbs] @m279[vth] @m279[vgsteff] @m279[vdsat] @m279[vdseff] @m279[id] @m279[gm] @m279[gds] @m279[gmbs] @m280[vth] @m280[vgsteff] @m280[vdsat] @m280[vdseff] @m280[id] @m280[gm] @m280[gds] @m280[gmbs] @m281[vth] @m281[vgsteff] @m281[vdsat] @m281[vdseff] @m281[id] @m281[gm] @m281[gds] @m281[gmbs] @m282[vth] @m282[vgsteff] @m282[vdsat] @m282[vdseff] @m282[id] @m282[gm] @m282[gds] @m282[gmbs] @m283[vth] @m283[vgsteff] @m283[vdsat] @m283[vdseff] @m283[id] @m283[gm] @m283[gds] @m283[gmbs] @m284[vth] @m284[vgsteff] @m284[vdsat] @m284[vdseff] @m284[id] @m284[gm] @m284[gds] @m284[gmbs] @m285[vth] @m285[vgsteff] @m285[vdsat] @m285[vdseff] @m285[id] @m285[gm] @m285[gds] @m285[gmbs] @m286[vth] @m286[vgsteff] @m286[vdsat] @m286[vdseff] @m286[id] @m286[gm] @m286[gds] @m286[gmbs] @m287[vth] @m287[vgsteff] @m287[vdsat] @m287[vdseff] @m287[id] @m287[gm] @m287[gds] @m287[gmbs] @m288[vth] @m288[vgsteff] @m288[vdsat] @m288[vdseff] @m288[id] @m288[gm] @m288[gds] @m288[gmbs] @m289[vth] @m289[vgsteff] @m289[vdsat] @m289[vdseff] @m289[id] @m289[gm] @m289[gds] @m289[gmbs] @m290[vth] @m290[vgsteff] @m290[vdsat] @m290[vdseff] @m290[id] @m290[gm] @m290[gds] @m290[gmbs] @m291[vth] @m291[vgsteff] @m291[vdsat] @m291[vdseff] @m291[id] @m291[gm] @m291[gds] @m291[gmbs] @m292[vth] @m292[vgsteff] @m292[vdsat] @m292[vdseff] @m292[id] @m292[gm] @m292[gds] @m292[gmbs] @m293[vth] @m293[vgsteff] @m293[vdsat] @m293[vdseff] @m293[id] @m293[gm] @m293[gds] @m293[gmbs] @m294[vth] @m294[vgsteff] @m294[vdsat] @m294[vdseff] @m294[id] @m294[gm] @m294[gds] @m294[gmbs] @m295[vth] @m295[vgsteff] @m295[vdsat] @m295[vdseff] @m295[id] @m295[gm] @m295[gds] @m295[gmbs] @m296[vth] @m296[vgsteff] @m296[vdsat] @m296[vdseff] @m296[id] @m296[gm] @m296[gds] @m296[gmbs] @m297[vth] @m297[vgsteff] @m297[vdsat] @m297[vdseff] @m297[id] @m297[gm] @m297[gds] @m297[gmbs] @m298[vth] @m298[vgsteff] @m298[vdsat] @m298[vdseff] @m298[id] @m298[gm] @m298[gds] @m298[gmbs] @m299[vth] @m299[vgsteff] @m299[vdsat] @m299[vdseff] @m299[id] @m299[gm] @m299[gds] @m299[gmbs] @m300[vth] @m300[vgsteff] @m300[vdsat] @m300[vdseff] @m300[id] @m300[gm] @m300[gds] @m300[gmbs] @m301[vth] @m301[vgsteff] @m301[vdsat] @m301[vdseff] @m301[id] @m301[gm] @m301[gds] @m301[gmbs] @m302[vth] @m302[vgsteff] @m302[vdsat] @m302[vdseff] @m302[id] @m302[gm] @m302[gds] @m302[gmbs] @m303[vth] @m303[vgsteff] @m303[vdsat] @m303[vdseff] @m303[id] @m303[gm] @m303[gds] @m303[gmbs] @m304[vth] @m304[vgsteff] @m304[vdsat] @m304[vdseff] @m304[id] @m304[gm] @m304[gds] @m304[gmbs] @m305[vth] @m305[vgsteff] @m305[vdsat] @m305[vdseff] @m305[id] @m305[gm] @m305[gds] @m305[gmbs] @m306[vth] @m306[vgsteff] @m306[vdsat] @m306[vdseff] @m306[id] @m306[gm] @m306[gds] @m306[gmbs] @m307[vth] @m307[vgsteff] @m307[vdsat] @m307[vdseff] @m307[id] @m307[gm] @m307[gds] @m307[gmbs] @m308[vth] @m308[vgsteff] @m308[vdsat] @m308[vdseff] @m308[id] @m308[gm] @m308[gds] @m308[gmbs] @m309[vth] @m309[vgsteff] @m309[vdsat] @m309[vdseff] @m309[id] @m309[gm] @m309[gds] @m309[gmbs] @m310[vth] @m310[vgsteff] @m310[vdsat] @m310[vdseff] @m310[id] @m310[gm] @m310[gds] @m310[gmbs] @m311[vth] @m311[vgsteff] @m311[vdsat] @m311[vdseff] @m311[id] @m311[gm] @m311[gds] @m311[gmbs] @m312[vth] @m312[vgsteff] @m312[vdsat] @m312[vdseff] @m312[id] @m312[gm] @m312[gds] @m312[gmbs] @m313[vth] @m313[vgsteff] @m313[vdsat] @m313[vdseff] @m313[id] @m313[gm] @m313[gds] @m313[gmbs] @m314[vth] @m314[vgsteff] @m314[vdsat] @m314[vdseff] @m314[id] @m314[gm] @m314[gds] @m314[gmbs] @m315[vth] @m315[vgsteff] @m315[vdsat] @m315[vdseff] @m315[id] @m315[gm] @m315[gds] @m315[gmbs] @m316[vth] @m316[vgsteff] @m316[vdsat] @m316[vdseff] @m316[id] @m316[gm] @m316[gds] @m316[gmbs] @m317[vth] @m317[vgsteff] @m317[vdsat] @m317[vdseff] @m317[id] @m317[gm] @m317[gds] @m317[gmbs] @m318[vth] @m318[vgsteff] @m318[vdsat] @m318[vdseff] @m318[id] @m318[gm] @m318[gds] @m318[gmbs] @m319[vth] @m319[vgsteff] @m319[vdsat] @m319[vdseff] @m319[id] @m319[gm] @m319[gds] @m319[gmbs] @m320[vth] @m320[vgsteff] @m320[vdsat] @m320[vdseff] @m320[id] @m320[gm] @m320[gds] @m320[gmbs] @m321[vth] @m321[vgsteff] @m321[vdsat] @m321[vdseff] @m321[id] @m321[gm] @m321[gds] @m321[gmbs] @m322[vth] @m322[vgsteff] @m322[vdsat] @m322[vdseff] @m322[id] @m322[gm] @m322[gds] @m322[gmbs] @m323[vth] @m323[vgsteff] @m323[vdsat] @m323[vdseff] @m323[id] @m323[gm] @m323[gds] @m323[gmbs] @m324[vth] @m324[vgsteff] @m324[vdsat] @m324[vdseff] @m324[id] @m324[gm] @m324[gds] @m324[gmbs] @m325[vth] @m325[vgsteff] @m325[vdsat] @m325[vdseff] @m325[id] @m325[gm] @m325[gds] @m325[gmbs] @m326[vth] @m326[vgsteff] @m326[vdsat] @m326[vdseff] @m326[id] @m326[gm] @m326[gds] @m326[gmbs] @m327[vth] @m327[vgsteff] @m327[vdsat] @m327[vdseff] @m327[id] @m327[gm] @m327[gds] @m327[gmbs] @m328[vth] @m328[vgsteff] @m328[vdsat] @m328[vdseff] @m328[id] @m328[gm] @m328[gds] @m328[gmbs] @m329[vth] @m329[vgsteff] @m329[vdsat] @m329[vdseff] @m329[id] @m329[gm] @m329[gds] @m329[gmbs] @m330[vth] @m330[vgsteff] @m330[vdsat] @m330[vdseff] @m330[id] @m330[gm] @m330[gds] @m330[gmbs] @m331[vth] @m331[vgsteff] @m331[vdsat] @m331[vdseff] @m331[id] @m331[gm] @m331[gds] @m331[gmbs] @m332[vth] @m332[vgsteff] @m332[vdsat] @m332[vdseff] @m332[id] @m332[gm] @m332[gds] @m332[gmbs] @m333[vth] @m333[vgsteff] @m333[vdsat] @m333[vdseff] @m333[id] @m333[gm] @m333[gds] @m333[gmbs] @m334[vth] @m334[vgsteff] @m334[vdsat] @m334[vdseff] @m334[id] @m334[gm] @m334[gds] @m334[gmbs] @m335[vth] @m335[vgsteff] @m335[vdsat] @m335[vdseff] @m335[id] @m335[gm] @m335[gds] @m335[gmbs] @m336[vth] @m336[vgsteff] @m336[vdsat] @m336[vdseff] @m336[id] @m336[gm] @m336[gds] @m336[gmbs] @m337[vth] @m337[vgsteff] @m337[vdsat] @m337[vdseff] @m337[id] @m337[gm] @m337[gds] @m337[gmbs] @m338[vth] @m338[vgsteff] @m338[vdsat] @m338[vdseff] @m338[id] @m338[gm] @m338[gds] @m338[gmbs] @m339[vth] @m339[vgsteff] @m339[vdsat] @m339[vdseff] @m339[id] @m339[gm] @m339[gds] @m339[gmbs] @m340[vth] @m340[vgsteff] @m340[vdsat] @m340[vdseff] @m340[id] @m340[gm] @m340[gds] @m340[gmbs] @m341[vth] @m341[vgsteff] @m341[vdsat] @m341[vdseff] @m341[id] @m341[gm] @m341[gds] @m341[gmbs] @m342[vth] @m342[vgsteff] @m342[vdsat] @m342[vdseff] @m342[id] @m342[gm] @m342[gds] @m342[gmbs] @m343[vth] @m343[vgsteff] @m343[vdsat] @m343[vdseff] @m343[id] @m343[gm] @m343[gds] @m343[gmbs] @m344[vth] @m344[vgsteff] @m344[vdsat] @m344[vdseff] @m344[id] @m344[gm] @m344[gds] @m344[gmbs] @m345[vth] @m345[vgsteff] @m345[vdsat] @m345[vdseff] @m345[id] @m345[gm] @m345[gds] @m345[gmbs] @m346[vth] @m346[vgsteff] @m346[vdsat] @m346[vdseff] @m346[id] @m346[gm] @m346[gds] @m346[gmbs] @m347[vth] @m347[vgsteff] @m347[vdsat] @m347[vdseff] @m347[id] @m347[gm] @m347[gds] @m347[gmbs] @m348[vth] @m348[vgsteff] @m348[vdsat] @m348[vdseff] @m348[id] @m348[gm] @m348[gds] @m348[gmbs] @m349[vth] @m349[vgsteff] @m349[vdsat] @m349[vdseff] @m349[id] @m349[gm] @m349[gds] @m349[gmbs] @m350[vth] @m350[vgsteff] @m350[vdsat] @m350[vdseff] @m350[id] @m350[gm] @m350[gds] @m350[gmbs] @m351[vth] @m351[vgsteff] @m351[vdsat] @m351[vdseff] @m351[id] @m351[gm] @m351[gds] @m351[gmbs] @m352[vth] @m352[vgsteff] @m352[vdsat] @m352[vdseff] @m352[id] @m352[gm] @m352[gds] @m352[gmbs] @m353[vth] @m353[vgsteff] @m353[vdsat] @m353[vdseff] @m353[id] @m353[gm] @m353[gds] @m353[gmbs] @m354[vth] @m354[vgsteff] @m354[vdsat] @m354[vdseff] @m354[id] @m354[gm] @m354[gds] @m354[gmbs] @m355[vth] @m355[vgsteff] @m355[vdsat] @m355[vdseff] @m355[id] @m355[gm] @m355[gds] @m355[gmbs] @m356[vth] @m356[vgsteff] @m356[vdsat] @m356[vdseff] @m356[id] @m356[gm] @m356[gds] @m356[gmbs] @m357[vth] @m357[vgsteff] @m357[vdsat] @m357[vdseff] @m357[id] @m357[gm] @m357[gds] @m357[gmbs] @m358[vth] @m358[vgsteff] @m358[vdsat] @m358[vdseff] @m358[id] @m358[gm] @m358[gds] @m358[gmbs] @m359[vth] @m359[vgsteff] @m359[vdsat] @m359[vdseff] @m359[id] @m359[gm] @m359[gds] @m359[gmbs] @m360[vth] @m360[vgsteff] @m360[vdsat] @m360[vdseff] @m360[id] @m360[gm] @m360[gds] @m360[gmbs] @m361[vth] @m361[vgsteff] @m361[vdsat] @m361[vdseff] @m361[id] @m361[gm] @m361[gds] @m361[gmbs] @m362[vth] @m362[vgsteff] @m362[vdsat] @m362[vdseff] @m362[id] @m362[gm] @m362[gds] @m362[gmbs] @m363[vth] @m363[vgsteff] @m363[vdsat] @m363[vdseff] @m363[id] @m363[gm] @m363[gds] @m363[gmbs] @m364[vth] @m364[vgsteff] @m364[vdsat] @m364[vdseff] @m364[id] @m364[gm] @m364[gds] @m364[gmbs] @m365[vth] @m365[vgsteff] @m365[vdsat] @m365[vdseff] @m365[id] @m365[gm] @m365[gds] @m365[gmbs] @m366[vth] @m366[vgsteff] @m366[vdsat] @m366[vdseff] @m366[id] @m366[gm] @m366[gds] @m366[gmbs] @m367[vth] @m367[vgsteff] @m367[vdsat] @m367[vdseff] @m367[id] @m367[gm] @m367[gds] @m367[gmbs] @m368[vth] @m368[vgsteff] @m368[vdsat] @m368[vdseff] @m368[id] @m368[gm] @m368[gds] @m368[gmbs] @m369[vth] @m369[vgsteff] @m369[vdsat] @m369[vdseff] @m369[id] @m369[gm] @m369[gds] @m369[gmbs] @m370[vth] @m370[vgsteff] @m370[vdsat] @m370[vdseff] @m370[id] @m370[gm] @m370[gds] @m370[gmbs] @m371[vth] @m371[vgsteff] @m371[vdsat] @m371[vdseff] @m371[id] @m371[gm] @m371[gds] @m371[gmbs] @m372[vth] @m372[vgsteff] @m372[vdsat] @m372[vdseff] @m372[id] @m372[gm] @m372[gds] @m372[gmbs] @m373[vth] @m373[vgsteff] @m373[vdsat] @m373[vdseff] @m373[id] @m373[gm] @m373[gds] @m373[gmbs] @m374[vth] @m374[vgsteff] @m374[vdsat] @m374[vdseff] @m374[id] @m374[gm] @m374[gds] @m374[gmbs]
* reltol: 2e-4
m1 d1 g1 0 b1 xa1 w=10u l=0.15u sa=1u sb=1u
vd1 d1 0 1.00
vg1 g1 0 1.50
vb1 b1 0 0.00
m2 d2 g2 0 b2 ya1_1 w=10u l=0.15u sa=1u sb=1u
vd2 d2 0 1.00
vg2 g2 0 1.50
vb2 b2 0 0.00
m3 d3 g3 0 b3 xa1 w=10u l=0.5u sa=1u sb=1u
vd3 d3 0 1.00
vg3 g3 0 1.50
vb3 b3 0 0.00
m4 d4 g4 0 b4 ya1_2 w=10u l=0.5u sa=1u sb=1u
vd4 d4 0 1.00
vg4 g4 0 1.50
vb4 b4 0 0.00
m5 d5 g5 0 b5 xa1 w=10u l=2u sa=1u sb=1u
vd5 d5 0 1.00
vg5 g5 0 1.50
vb5 b5 0 0.00
m6 d6 g6 0 b6 ya1_3 w=10u l=2u sa=1u sb=1u
vd6 d6 0 1.00
vg6 g6 0 1.50
vb6 b6 0 0.00
m7 d7 g7 0 b7 xa1 w=10u l=5u sa=1u sb=1u
vd7 d7 0 1.00
vg7 g7 0 1.50
vb7 b7 0 0.00
m8 d8 g8 0 b8 ya1_4 w=10u l=5u sa=1u sb=1u
vd8 d8 0 1.00
vg8 g8 0 1.50
vb8 b8 0 0.00
m9 d9 g9 0 b9 xa1 w=10u l=0.5u sa=1u sb=1u
vd9 d9 0 0.05
vg9 g9 0 1.50
vb9 b9 0 0.50
m10 d10 g10 0 b10 ya1_5 w=10u l=0.5u sa=1u sb=1u
vd10 d10 0 0.05
vg10 g10 0 1.50
vb10 b10 0 0.50
m11 d11 g11 0 b11 xa2 w=10u l=0.15u sa=1u sb=1u
vd11 d11 0 1.00
vg11 g11 0 1.50
vb11 b11 0 0.00
m12 d12 g12 0 b12 ya2_1 w=10u l=0.15u sa=1u sb=1u
vd12 d12 0 1.00
vg12 g12 0 1.50
vb12 b12 0 0.00
m13 d13 g13 0 b13 xa2 w=10u l=0.5u sa=1u sb=1u
vd13 d13 0 1.00
vg13 g13 0 1.50
vb13 b13 0 0.00
m14 d14 g14 0 b14 ya2_2 w=10u l=0.5u sa=1u sb=1u
vd14 d14 0 1.00
vg14 g14 0 1.50
vb14 b14 0 0.00
m15 d15 g15 0 b15 xa2 w=10u l=1u sa=1u sb=1u
vd15 d15 0 1.00
vg15 g15 0 1.50
vb15 b15 0 0.00
m16 d16 g16 0 b16 ya2_3 w=10u l=1u sa=1u sb=1u
vd16 d16 0 1.00
vg16 g16 0 1.50
vb16 b16 0 0.00
m17 d17 g17 0 b17 xa2 w=10u l=5u sa=1u sb=1u
vd17 d17 0 1.00
vg17 g17 0 1.50
vb17 b17 0 0.00
m18 d18 g18 0 b18 ya2_4 w=10u l=5u sa=1u sb=1u
vd18 d18 0 1.00
vg18 g18 0 1.50
vb18 b18 0 0.00
m19 d19 g19 0 b19 xa2 w=10u l=0.5u sa=1u sb=1u
vd19 d19 0 1.00
vg19 g19 0 1.80
vb19 b19 0 -1.00
m20 d20 g20 0 b20 ya2_5 w=10u l=0.5u sa=1u sb=1u
vd20 d20 0 1.00
vg20 g20 0 1.80
vb20 b20 0 -1.00
m21 d21 g21 0 b21 xa2 w=10u l=1u sa=1u sb=1u
vd21 d21 0 0.05
vg21 g21 0 0.50
vb21 b21 0 0.00
m22 d22 g22 0 b22 ya2_6 w=10u l=1u sa=1u sb=1u
vd22 d22 0 0.05
vg22 g22 0 0.50
vb22 b22 0 0.00
m23 d23 g23 0 b23 xa2 w=10u l=2u sa=1u sb=1u
vd23 d23 0 -0.10
vg23 g23 0 -0.30
vb23 b23 0 0.00
m24 d24 g24 0 b24 ya2_7 w=10u l=2u sa=1u sb=1u
vd24 d24 0 -0.10
vg24 g24 0 -0.30
vb24 b24 0 0.00
m25 d25 g25 0 b25 xa3 w=10u l=0.5u sa=1u sb=1u
vd25 d25 0 1.00
vg25 g25 0 1.50
vb25 b25 0 0.00
m26 d26 g26 0 b26 ya3_1 w=10u l=0.5u sa=1u sb=1u
vd26 d26 0 1.00
vg26 g26 0 1.50
vb26 b26 0 0.00
m27 d27 g27 0 b27 xa3 w=10u l=1u sa=1u sb=1u
vd27 d27 0 1.00
vg27 g27 0 1.50
vb27 b27 0 0.00
m28 d28 g28 0 b28 ya3_2 w=10u l=1u sa=1u sb=1u
vd28 d28 0 1.00
vg28 g28 0 1.50
vb28 b28 0 0.00
m29 d29 g29 0 b29 xa3 w=10u l=2u sa=1u sb=1u
vd29 d29 0 1.00
vg29 g29 0 1.50
vb29 b29 0 0.00
m30 d30 g30 0 b30 ya3_3 w=10u l=2u sa=1u sb=1u
vd30 d30 0 1.00
vg30 g30 0 1.50
vb30 b30 0 0.00
m31 d31 g31 0 b31 xa4 w=10u l=0.15u sa=1u sb=1u
vd31 d31 0 1.00
vg31 g31 0 1.50
vb31 b31 0 0.00
m32 d32 g32 0 b32 ya4_1 w=10u l=0.15u sa=1u sb=1u
vd32 d32 0 1.00
vg32 g32 0 1.50
vb32 b32 0 0.00
m33 d33 g33 0 b33 xa4 w=10u l=1u sa=1u sb=1u
vd33 d33 0 1.00
vg33 g33 0 1.50
vb33 b33 0 0.00
m34 d34 g34 0 b34 ya4_2 w=10u l=1u sa=1u sb=1u
vd34 d34 0 1.00
vg34 g34 0 1.50
vb34 b34 0 0.00
m35 d35 g35 0 b35 xa4 w=10u l=5u sa=1u sb=1u
vd35 d35 0 1.00
vg35 g35 0 1.50
vb35 b35 0 0.00
m36 d36 g36 0 b36 ya4_3 w=10u l=5u sa=1u sb=1u
vd36 d36 0 1.00
vg36 g36 0 1.50
vb36 b36 0 0.00
m37 d37 g37 0 b37 xa5 w=10u l=0.15u sa=1u sb=1u
vd37 d37 0 1.00
vg37 g37 0 1.50
vb37 b37 0 0.00
m38 d38 g38 0 b38 ya5_1 w=10u l=0.15u sa=1u sb=1u
vd38 d38 0 1.00
vg38 g38 0 1.50
vb38 b38 0 0.00
m39 d39 g39 0 b39 xa5 w=10u l=0.5u sa=1u sb=1u
vd39 d39 0 1.00
vg39 g39 0 1.50
vb39 b39 0 0.00
m40 d40 g40 0 b40 ya5_2 w=10u l=0.5u sa=1u sb=1u
vd40 d40 0 1.00
vg40 g40 0 1.50
vb40 b40 0 0.00
m41 d41 g41 0 b41 xa5 w=10u l=1u sa=1u sb=1u
vd41 d41 0 1.00
vg41 g41 0 1.50
vb41 b41 0 0.00
m42 d42 g42 0 b42 ya5_3 w=10u l=1u sa=1u sb=1u
vd42 d42 0 1.00
vg42 g42 0 1.50
vb42 b42 0 0.00
m43 d43 g43 0 b43 xa5 w=10u l=5u sa=1u sb=1u
vd43 d43 0 1.00
vg43 g43 0 1.50
vb43 b43 0 0.00
m44 d44 g44 0 b44 ya5_4 w=10u l=5u sa=1u sb=1u
vd44 d44 0 1.00
vg44 g44 0 1.50
vb44 b44 0 0.00
m45 d45 g45 0 b45 xa5 w=10u l=1u sa=1u sb=1u
vd45 d45 0 0.05
vg45 g45 0 1.50
vb45 b45 0 0.50
m46 d46 g46 0 b46 ya5_5 w=10u l=1u sa=1u sb=1u
vd46 d46 0 0.05
vg46 g46 0 1.50
vb46 b46 0 0.50
m47 d47 g47 0 b47 xa6 w=10u l=0.15u sa=1u sb=1u
vd47 d47 0 1.00
vg47 g47 0 1.50
vb47 b47 0 0.00
m48 d48 g48 0 b48 ya6_1 w=10u l=0.15u sa=1u sb=1u
vd48 d48 0 1.00
vg48 g48 0 1.50
vb48 b48 0 0.00
m49 d49 g49 0 b49 xa6 w=10u l=0.5u sa=1u sb=1u
vd49 d49 0 1.00
vg49 g49 0 1.50
vb49 b49 0 0.00
m50 d50 g50 0 b50 ya6_2 w=10u l=0.5u sa=1u sb=1u
vd50 d50 0 1.00
vg50 g50 0 1.50
vb50 b50 0 0.00
m51 d51 g51 0 b51 xa6 w=10u l=1u sa=1u sb=1u
vd51 d51 0 1.00
vg51 g51 0 1.50
vb51 b51 0 0.00
m52 d52 g52 0 b52 ya6_3 w=10u l=1u sa=1u sb=1u
vd52 d52 0 1.00
vg52 g52 0 1.50
vb52 b52 0 0.00
m53 d53 g53 0 b53 xa6 w=10u l=2u sa=1u sb=1u
vd53 d53 0 1.00
vg53 g53 0 1.50
vb53 b53 0 0.00
m54 d54 g54 0 b54 ya6_4 w=10u l=2u sa=1u sb=1u
vd54 d54 0 1.00
vg54 g54 0 1.50
vb54 b54 0 0.00
m55 d55 g55 0 b55 xa6 w=10u l=1u sa=1u sb=1u
vd55 d55 0 -0.10
vg55 g55 0 -0.30
vb55 b55 0 0.00
m56 d56 g56 0 b56 ya6_5 w=10u l=1u sa=1u sb=1u
vd56 d56 0 -0.10
vg56 g56 0 -0.30
vb56 b56 0 0.00
m57 d57 g57 0 b57 xa7 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd57 d57 0 1.00
vg57 g57 0 1.50
vb57 b57 0 0.00
m58 d58 g58 0 b58 ya7_1 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd58 d58 0 1.00
vg58 g58 0 1.50
vb58 b58 0 0.00
m59 d59 g59 0 b59 xa7 w=10u l=1u sa=1u sb=1u nf=4 sd=0.5u
vd59 d59 0 1.00
vg59 g59 0 1.50
vb59 b59 0 0.00
m60 d60 g60 0 b60 ya7_2 w=10u l=1u sa=1u sb=1u nf=4 sd=0.5u
vd60 d60 0 1.00
vg60 g60 0 1.50
vb60 b60 0 0.00
m61 d61 g61 0 b61 xa7 w=4u l=1u sa=1u sb=1u nf=2 sd=1u
vd61 d61 0 1.00
vg61 g61 0 1.50
vb61 b61 0 0.00
m62 d62 g62 0 b62 ya7_3 w=4u l=1u sa=1u sb=1u nf=2 sd=1u
vd62 d62 0 1.00
vg62 g62 0 1.50
vb62 b62 0 0.00
m63 d63 g63 0 b63 xa7 w=10u l=1u sa=0.5u sb=2u nf=2 sd=1u
vd63 d63 0 1.00
vg63 g63 0 1.50
vb63 b63 0 0.00
m64 d64 g64 0 b64 ya7_4 w=10u l=1u sa=0.5u sb=2u nf=2 sd=1u
vd64 d64 0 1.00
vg64 g64 0 1.50
vb64 b64 0 0.00
m65 d65 g65 0 b65 xa7 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd65 d65 0 0.05
vg65 g65 0 1.50
vb65 b65 0 0.50
m66 d66 g66 0 b66 ya7_5 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd66 d66 0 0.05
vg66 g66 0 1.50
vb66 b66 0 0.50
m67 d67 g67 0 b67 xa8 w=1u l=0.5u sa=1u sb=1u
vd67 d67 0 1.00
vg67 g67 0 1.50
vb67 b67 0 0.00
m68 d68 g68 0 b68 ya8_1 w=1u l=0.5u sa=1u sb=1u
vd68 d68 0 1.00
vg68 g68 0 1.50
vb68 b68 0 0.00
m69 d69 g69 0 b69 xa8 w=10u l=0.5u sa=1u sb=1u
vd69 d69 0 1.00
vg69 g69 0 1.50
vb69 b69 0 0.00
m70 d70 g70 0 b70 ya8_2 w=10u l=0.5u sa=1u sb=1u
vd70 d70 0 1.00
vg70 g70 0 1.50
vb70 b70 0 0.00
m71 d71 g71 0 b71 xa8 w=1u l=1u sa=1u sb=1u
vd71 d71 0 1.00
vg71 g71 0 1.50
vb71 b71 0 0.00
m72 d72 g72 0 b72 ya8_3 w=1u l=1u sa=1u sb=1u
vd72 d72 0 1.00
vg72 g72 0 1.50
vb72 b72 0 0.00
m73 d73 g73 0 b73 xa8 w=10u l=1u sa=1u sb=1u
vd73 d73 0 1.00
vg73 g73 0 1.50
vb73 b73 0 0.00
m74 d74 g74 0 b74 ya8_4 w=10u l=1u sa=1u sb=1u
vd74 d74 0 1.00
vg74 g74 0 1.50
vb74 b74 0 0.00
m75 d75 g75 0 b75 xa9 w=10u l=1u sa=1u sb=1u delvto=0.05
vd75 d75 0 1.00
vg75 g75 0 1.50
vb75 b75 0 0.00
m76 d76 g76 0 b76 ya9_1 w=10u l=1u sa=1u sb=1u delvto=0.05
vd76 d76 0 1.00
vg76 g76 0 1.50
vb76 b76 0 0.00
m77 d77 g77 0 b77 xa9 w=10u l=1u sa=1u sb=1u m=3
vd77 d77 0 1.00
vg77 g77 0 1.50
vb77 b77 0 0.00
m78 d78 g78 0 b78 ya9_2 w=10u l=1u sa=1u sb=1u m=3
vd78 d78 0 1.00
vg78 g78 0 1.50
vb78 b78 0 0.00
m79 d79 g79 0 b79 xa9 w=10u l=0.5u sa=1u sb=1u delvto=0.05
vd79 d79 0 1.00
vg79 g79 0 1.50
vb79 b79 0 0.00
m80 d80 g80 0 b80 ya9_3 w=10u l=0.5u sa=1u sb=1u delvto=0.05
vd80 d80 0 1.00
vg80 g80 0 1.50
vb80 b80 0 0.00
m81 d81 g81 0 b81 xb1 w=1u l=0.5u sa=1u sb=1u
vd81 d81 0 1.00
vg81 g81 0 1.50
vb81 b81 0 0.00
m82 d82 g82 0 b82 yb1_1 w=1u l=0.5u sa=1u sb=1u
vd82 d82 0 1.00
vg82 g82 0 1.50
vb82 b82 0 0.00
m83 d83 g83 0 b83 xb1 w=5u l=0.5u sa=1u sb=1u
vd83 d83 0 1.00
vg83 g83 0 1.50
vb83 b83 0 0.00
m84 d84 g84 0 b84 yb1_2 w=5u l=0.5u sa=1u sb=1u
vd84 d84 0 1.00
vg84 g84 0 1.50
vb84 b84 0 0.00
m85 d85 g85 0 b85 xb1 w=1u l=1u sa=1u sb=1u
vd85 d85 0 1.00
vg85 g85 0 1.50
vb85 b85 0 0.00
m86 d86 g86 0 b86 yb1_3 w=1u l=1u sa=1u sb=1u
vd86 d86 0 1.00
vg86 g86 0 1.50
vb86 b86 0 0.00
m87 d87 g87 0 b87 xb1 w=5u l=2u sa=1u sb=1u
vd87 d87 0 1.00
vg87 g87 0 1.50
vb87 b87 0 0.00
m88 d88 g88 0 b88 yb1_4 w=5u l=2u sa=1u sb=1u
vd88 d88 0 1.00
vg88 g88 0 1.50
vb88 b88 0 0.00
m89 d89 g89 0 b89 xb1 w=1u l=1u sa=1u sb=1u
vd89 d89 0 1.00
vg89 g89 0 1.50
vb89 b89 0 -1.00
m90 d90 g90 0 b90 yb1_5 w=1u l=1u sa=1u sb=1u
vd90 d90 0 1.00
vg90 g90 0 1.50
vb90 b90 0 -1.00
m91 d91 g91 0 b91 xb2 w=1u l=0.5u sa=1u sb=1u
vd91 d91 0 1.00
vg91 g91 0 1.50
vb91 b91 0 0.00
m92 d92 g92 0 b92 yb2_1 w=1u l=0.5u sa=1u sb=1u
vd92 d92 0 1.00
vg92 g92 0 1.50
vb92 b92 0 0.00
m93 d93 g93 0 b93 xb2 w=5u l=0.5u sa=1u sb=1u
vd93 d93 0 1.00
vg93 g93 0 1.50
vb93 b93 0 0.00
m94 d94 g94 0 b94 yb2_2 w=5u l=0.5u sa=1u sb=1u
vd94 d94 0 1.00
vg94 g94 0 1.50
vb94 b94 0 0.00
m95 d95 g95 0 b95 xb2 w=1u l=1u sa=1u sb=1u
vd95 d95 0 1.00
vg95 g95 0 1.50
vb95 b95 0 0.00
m96 d96 g96 0 b96 yb2_3 w=1u l=1u sa=1u sb=1u
vd96 d96 0 1.00
vg96 g96 0 1.50
vb96 b96 0 0.00
m97 d97 g97 0 b97 xb2 w=5u l=2u sa=1u sb=1u
vd97 d97 0 1.00
vg97 g97 0 1.50
vb97 b97 0 0.00
m98 d98 g98 0 b98 yb2_4 w=5u l=2u sa=1u sb=1u
vd98 d98 0 1.00
vg98 g98 0 1.50
vb98 b98 0 0.00
m99 d99 g99 0 b99 xb2 w=1u l=1u sa=1u sb=1u
vd99 d99 0 -0.10
vg99 g99 0 -0.30
vb99 b99 0 0.00
m100 d100 g100 0 b100 yb2_5 w=1u l=1u sa=1u sb=1u
vd100 d100 0 -0.10
vg100 g100 0 -0.30
vb100 b100 0 0.00
m101 d101 g101 0 b101 xb3 w=1u l=0.5u sa=1u sb=1u
vd101 d101 0 1.00
vg101 g101 0 1.50
vb101 b101 0 0.00
m102 d102 g102 0 b102 yb3_1 w=1u l=0.5u sa=1u sb=1u
vd102 d102 0 1.00
vg102 g102 0 1.50
vb102 b102 0 0.00
m103 d103 g103 0 b103 xb3 w=5u l=0.5u sa=1u sb=1u
vd103 d103 0 1.00
vg103 g103 0 1.50
vb103 b103 0 0.00
m104 d104 g104 0 b104 yb3_2 w=5u l=0.5u sa=1u sb=1u
vd104 d104 0 1.00
vg104 g104 0 1.50
vb104 b104 0 0.00
m105 d105 g105 0 b105 xb3 w=1u l=1u sa=1u sb=1u
vd105 d105 0 1.00
vg105 g105 0 1.50
vb105 b105 0 0.00
m106 d106 g106 0 b106 yb3_3 w=1u l=1u sa=1u sb=1u
vd106 d106 0 1.00
vg106 g106 0 1.50
vb106 b106 0 0.00
m107 d107 g107 0 b107 xb3 w=5u l=2u sa=1u sb=1u
vd107 d107 0 1.00
vg107 g107 0 1.50
vb107 b107 0 0.00
m108 d108 g108 0 b108 yb3_4 w=5u l=2u sa=1u sb=1u
vd108 d108 0 1.00
vg108 g108 0 1.50
vb108 b108 0 0.00
m109 d109 g109 0 b109 xb3 w=1u l=1u sa=1u sb=1u
vd109 d109 0 0.05
vg109 g109 0 1.50
vb109 b109 0 0.50
m110 d110 g110 0 b110 yb3_5 w=1u l=1u sa=1u sb=1u
vd110 d110 0 0.05
vg110 g110 0 1.50
vb110 b110 0 0.50
m111 d111 g111 0 b111 xb4 w=1u l=0.15u sa=1u sb=1u
vd111 d111 0 1.00
vg111 g111 0 1.50
vb111 b111 0 0.00
m112 d112 g112 0 b112 yb4_1 w=1u l=0.15u sa=1u sb=1u
vd112 d112 0 1.00
vg112 g112 0 1.50
vb112 b112 0 0.00
m113 d113 g113 0 b113 xb4 w=1u l=1u sa=1u sb=1u
vd113 d113 0 1.00
vg113 g113 0 1.50
vb113 b113 0 0.00
m114 d114 g114 0 b114 yb4_2 w=1u l=1u sa=1u sb=1u
vd114 d114 0 1.00
vg114 g114 0 1.50
vb114 b114 0 0.00
m115 d115 g115 0 b115 xb4 w=10u l=1u sa=1u sb=1u
vd115 d115 0 1.00
vg115 g115 0 1.50
vb115 b115 0 0.00
m116 d116 g116 0 b116 yb4_3 w=10u l=1u sa=1u sb=1u
vd116 d116 0 1.00
vg116 g116 0 1.50
vb116 b116 0 0.00
m117 d117 g117 0 b117 xb4 w=10u l=5u sa=1u sb=1u
vd117 d117 0 1.00
vg117 g117 0 1.50
vb117 b117 0 0.00
m118 d118 g118 0 b118 yb4_4 w=10u l=5u sa=1u sb=1u
vd118 d118 0 1.00
vg118 g118 0 1.50
vb118 b118 0 0.00
m119 d119 g119 0 b119 xb4 w=1u l=1u sa=1u sb=1u
vd119 d119 0 1.00
vg119 g119 0 1.50
vb119 b119 0 -1.00
m120 d120 g120 0 b120 yb4_5 w=1u l=1u sa=1u sb=1u
vd120 d120 0 1.00
vg120 g120 0 1.50
vb120 b120 0 -1.00
m121 d121 g121 0 b121 xb5 w=1u l=0.5u sa=1u sb=1u
vd121 d121 0 1.00
vg121 g121 0 1.50
vb121 b121 0 0.00
m122 d122 g122 0 b122 yb5_1 w=1u l=0.5u sa=1u sb=1u
vd122 d122 0 1.00
vg122 g122 0 1.50
vb122 b122 0 0.00
m123 d123 g123 0 b123 xb5 w=5u l=0.5u sa=1u sb=1u
vd123 d123 0 1.00
vg123 g123 0 1.50
vb123 b123 0 0.00
m124 d124 g124 0 b124 yb5_2 w=5u l=0.5u sa=1u sb=1u
vd124 d124 0 1.00
vg124 g124 0 1.50
vb124 b124 0 0.00
m125 d125 g125 0 b125 xb5 w=1u l=1u sa=1u sb=1u
vd125 d125 0 1.00
vg125 g125 0 1.50
vb125 b125 0 0.00
m126 d126 g126 0 b126 yb5_3 w=1u l=1u sa=1u sb=1u
vd126 d126 0 1.00
vg126 g126 0 1.50
vb126 b126 0 0.00
m127 d127 g127 0 b127 xb6 w=1u l=0.5u sa=1u sb=1u
vd127 d127 0 1.00
vg127 g127 0 1.50
vb127 b127 0 0.00
m128 d128 g128 0 b128 yb6_1 w=1u l=0.5u sa=1u sb=1u
vd128 d128 0 1.00
vg128 g128 0 1.50
vb128 b128 0 0.00
m129 d129 g129 0 b129 xb6 w=5u l=0.5u sa=1u sb=1u
vd129 d129 0 1.00
vg129 g129 0 1.50
vb129 b129 0 0.00
m130 d130 g130 0 b130 yb6_2 w=5u l=0.5u sa=1u sb=1u
vd130 d130 0 1.00
vg130 g130 0 1.50
vb130 b130 0 0.00
m131 d131 g131 0 b131 xb6 w=1u l=1u sa=1u sb=1u
vd131 d131 0 1.00
vg131 g131 0 1.50
vb131 b131 0 0.00
m132 d132 g132 0 b132 yb6_3 w=1u l=1u sa=1u sb=1u
vd132 d132 0 1.00
vg132 g132 0 1.50
vb132 b132 0 0.00
m133 d133 g133 0 b133 xb7 w=1u l=0.5u sa=1u sb=1u
vd133 d133 0 1.00
vg133 g133 0 1.50
vb133 b133 0 0.00
m134 d134 g134 0 b134 yb7_1 w=1u l=0.5u sa=1u sb=1u
vd134 d134 0 1.00
vg134 g134 0 1.50
vb134 b134 0 0.00
m135 d135 g135 0 b135 xb7 w=1u l=1u sa=1u sb=1u
vd135 d135 0 1.00
vg135 g135 0 1.50
vb135 b135 0 0.00
m136 d136 g136 0 b136 yb7_2 w=1u l=1u sa=1u sb=1u
vd136 d136 0 1.00
vg136 g136 0 1.50
vb136 b136 0 0.00
m137 d137 g137 0 b137 xb7 w=5u l=2u sa=1u sb=1u
vd137 d137 0 1.00
vg137 g137 0 1.50
vb137 b137 0 0.00
m138 d138 g138 0 b138 yb7_3 w=5u l=2u sa=1u sb=1u
vd138 d138 0 1.00
vg138 g138 0 1.50
vb138 b138 0 0.00
m139 d139 g139 0 b139 xb7 w=1u l=1u sa=1u sb=1u
vd139 d139 0 1.00
vg139 g139 0 1.50
vb139 b139 0 -1.00
m140 d140 g140 0 b140 yb7_4 w=1u l=1u sa=1u sb=1u
vd140 d140 0 1.00
vg140 g140 0 1.50
vb140 b140 0 -1.00
m141 d141 g141 0 b141 xb8 w=1u l=0.5u sa=1u sb=1u
vd141 d141 0 1.00
vg141 g141 0 1.50
vb141 b141 0 0.00
m142 d142 g142 0 b142 yb8_1 w=1u l=0.5u sa=1u sb=1u
vd142 d142 0 1.00
vg142 g142 0 1.50
vb142 b142 0 0.00
m143 d143 g143 0 b143 xb8 w=1u l=1u sa=1u sb=1u
vd143 d143 0 1.00
vg143 g143 0 1.50
vb143 b143 0 0.00
m144 d144 g144 0 b144 yb8_2 w=1u l=1u sa=1u sb=1u
vd144 d144 0 1.00
vg144 g144 0 1.50
vb144 b144 0 0.00
m145 d145 g145 0 b145 xb8 w=5u l=2u sa=1u sb=1u
vd145 d145 0 1.00
vg145 g145 0 1.50
vb145 b145 0 0.00
m146 d146 g146 0 b146 yb8_3 w=5u l=2u sa=1u sb=1u
vd146 d146 0 1.00
vg146 g146 0 1.50
vb146 b146 0 0.00
m147 d147 g147 0 b147 xb8 w=1u l=1u sa=1u sb=1u
vd147 d147 0 1.00
vg147 g147 0 1.50
vb147 b147 0 -1.00
m148 d148 g148 0 b148 yb8_4 w=1u l=1u sa=1u sb=1u
vd148 d148 0 1.00
vg148 g148 0 1.50
vb148 b148 0 -1.00
m149 d149 g149 0 b149 xb9 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd149 d149 0 1.00
vg149 g149 0 1.50
vb149 b149 0 0.00
m150 d150 g150 0 b150 yb9_1 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd150 d150 0 1.00
vg150 g150 0 1.50
vb150 b150 0 0.00
m151 d151 g151 0 b151 xb9 w=10u l=1u sa=1u sb=1u nf=4 sd=1u
vd151 d151 0 1.00
vg151 g151 0 1.50
vb151 b151 0 0.00
m152 d152 g152 0 b152 yb9_2 w=10u l=1u sa=1u sb=1u nf=4 sd=1u
vd152 d152 0 1.00
vg152 g152 0 1.50
vb152 b152 0 0.00
m153 d153 g153 0 b153 xb9 w=4u l=1u sa=1u sb=1u nf=2 sd=1u
vd153 d153 0 1.00
vg153 g153 0 1.50
vb153 b153 0 0.00
m154 d154 g154 0 b154 yb9_3 w=4u l=1u sa=1u sb=1u nf=2 sd=1u
vd154 d154 0 1.00
vg154 g154 0 1.50
vb154 b154 0 0.00
m155 d155 g155 0 b155 xb10 w=10u l=1u sa=1u sb=1u
vd155 d155 0 1.00
vg155 g155 0 1.50
vb155 b155 0 0.00
m156 d156 g156 0 b156 yb10_1 w=10u l=1u sa=1u sb=1u
vd156 d156 0 1.00
vg156 g156 0 1.50
vb156 b156 0 0.00
m157 d157 g157 0 b157 xb10 w=1u l=1u sa=1u sb=1u
vd157 d157 0 1.00
vg157 g157 0 1.50
vb157 b157 0 0.00
m158 d158 g158 0 b158 yb10_2 w=1u l=1u sa=1u sb=1u
vd158 d158 0 1.00
vg158 g158 0 1.50
vb158 b158 0 0.00
m159 d159 g159 0 b159 xb10 w=10u l=0.5u sa=1u sb=1u
vd159 d159 0 1.00
vg159 g159 0 1.50
vb159 b159 0 0.00
m160 d160 g160 0 b160 yb10_3 w=10u l=0.5u sa=1u sb=1u
vd160 d160 0 1.00
vg160 g160 0 1.50
vb160 b160 0 0.00
m161 d161 g161 0 b161 xb11 w=10u l=1u sa=1u sb=1u
vd161 d161 0 1.00
vg161 g161 0 1.50
vb161 b161 0 0.00
m162 d162 g162 0 b162 yb11_1 w=10u l=1u sa=1u sb=1u
vd162 d162 0 1.00
vg162 g162 0 1.50
vb162 b162 0 0.00
m163 d163 g163 0 b163 xb11 w=1u l=1u sa=1u sb=1u
vd163 d163 0 1.00
vg163 g163 0 1.50
vb163 b163 0 0.00
m164 d164 g164 0 b164 yb11_2 w=1u l=1u sa=1u sb=1u
vd164 d164 0 1.00
vg164 g164 0 1.50
vb164 b164 0 0.00
m165 d165 g165 0 b165 xb12 w=1u l=0.15u sa=1u sb=1u
vd165 d165 0 1.00
vg165 g165 0 1.50
vb165 b165 0 0.00
m166 d166 g166 0 b166 yb12_1 w=1u l=0.15u sa=1u sb=1u
vd166 d166 0 1.00
vg166 g166 0 1.50
vb166 b166 0 0.00
m167 d167 g167 0 b167 xb12 w=1u l=1u sa=1u sb=1u
vd167 d167 0 1.00
vg167 g167 0 1.50
vb167 b167 0 0.00
m168 d168 g168 0 b168 yb12_2 w=1u l=1u sa=1u sb=1u
vd168 d168 0 1.00
vg168 g168 0 1.50
vb168 b168 0 0.00
m169 d169 g169 0 b169 xb12 w=10u l=1u sa=1u sb=1u
vd169 d169 0 1.00
vg169 g169 0 1.50
vb169 b169 0 0.00
m170 d170 g170 0 b170 yb12_3 w=10u l=1u sa=1u sb=1u
vd170 d170 0 1.00
vg170 g170 0 1.50
vb170 b170 0 0.00
m171 d171 g171 0 b171 xb12 w=10u l=5u sa=1u sb=1u
vd171 d171 0 1.00
vg171 g171 0 1.50
vb171 b171 0 0.00
m172 d172 g172 0 b172 yb12_4 w=10u l=5u sa=1u sb=1u
vd172 d172 0 1.00
vg172 g172 0 1.50
vb172 b172 0 0.00
m173 d173 g173 0 b173 xb13 w=1u l=0.5u sa=1u sb=1u
vd173 d173 0 1.00
vg173 g173 0 1.50
vb173 b173 0 0.00
m174 d174 g174 0 b174 yb13_1 w=1u l=0.5u sa=1u sb=1u
vd174 d174 0 1.00
vg174 g174 0 1.50
vb174 b174 0 0.00
m175 d175 g175 0 b175 xb13 w=1u l=1u sa=1u sb=1u
vd175 d175 0 1.00
vg175 g175 0 1.50
vb175 b175 0 0.00
m176 d176 g176 0 b176 yb13_2 w=1u l=1u sa=1u sb=1u
vd176 d176 0 1.00
vg176 g176 0 1.50
vb176 b176 0 0.00
m177 d177 g177 0 b177 xb13 w=1u l=2u sa=1u sb=1u
vd177 d177 0 1.00
vg177 g177 0 1.50
vb177 b177 0 0.00
m178 d178 g178 0 b178 yb13_3 w=1u l=2u sa=1u sb=1u
vd178 d178 0 1.00
vg178 g178 0 1.50
vb178 b178 0 0.00
m179 d179 g179 0 b179 xb13 w=1u l=1u sa=1u sb=1u
vd179 d179 0 1.00
vg179 g179 0 1.50
vb179 b179 0 -1.00
m180 d180 g180 0 b180 yb13_4 w=1u l=1u sa=1u sb=1u
vd180 d180 0 1.00
vg180 g180 0 1.50
vb180 b180 0 -1.00
m181 d181 g181 0 b181 xb14 w=10u l=1u sa=1u sb=1u delvto=0.05
vd181 d181 0 1.00
vg181 g181 0 1.50
vb181 b181 0 0.00
m182 d182 g182 0 b182 yb14_1 w=10u l=1u sa=1u sb=1u delvto=0.05
vd182 d182 0 1.00
vg182 g182 0 1.50
vb182 b182 0 0.00
m183 d183 g183 0 b183 xb14 w=10u l=1u sa=1u sb=1u m=3
vd183 d183 0 1.00
vg183 g183 0 1.50
vb183 b183 0 0.00
m184 d184 g184 0 b184 yb14_2 w=10u l=1u sa=1u sb=1u m=3
vd184 d184 0 1.00
vg184 g184 0 1.50
vb184 b184 0 0.00
m185 d185 g185 0 b185 xb14 w=10u l=2u sa=1u sb=1u m=3
vd185 d185 0 1.00
vg185 g185 0 1.50
vb185 b185 0 0.00
m186 d186 g186 0 b186 yb14_3 w=10u l=2u sa=1u sb=1u m=3
vd186 d186 0 1.00
vg186 g186 0 1.50
vb186 b186 0 0.00
m187 d187 g187 0 b187 xc1 w=1u l=0.5u sa=1u sb=1u
vd187 d187 0 1.00
vg187 g187 0 1.50
vb187 b187 0 0.00
m188 d188 g188 0 b188 yc1_1 w=1u l=0.5u sa=1u sb=1u
vd188 d188 0 1.00
vg188 g188 0 1.50
vb188 b188 0 0.00
m189 d189 g189 0 b189 xc1 w=5u l=1u sa=1u sb=1u
vd189 d189 0 1.00
vg189 g189 0 1.50
vb189 b189 0 0.00
m190 d190 g190 0 b190 yc1_2 w=5u l=1u sa=1u sb=1u
vd190 d190 0 1.00
vg190 g190 0 1.50
vb190 b190 0 0.00
m191 d191 g191 0 b191 xc1 w=10u l=1u sa=1u sb=1u
vd191 d191 0 1.00
vg191 g191 0 1.50
vb191 b191 0 0.00
m192 d192 g192 0 b192 yc1_3 w=10u l=1u sa=1u sb=1u
vd192 d192 0 1.00
vg192 g192 0 1.50
vb192 b192 0 0.00
m193 d193 g193 0 b193 xc1 w=5u l=2u sa=1u sb=1u
vd193 d193 0 1.00
vg193 g193 0 1.50
vb193 b193 0 0.00
m194 d194 g194 0 b194 yc1_4 w=5u l=2u sa=1u sb=1u
vd194 d194 0 1.00
vg194 g194 0 1.50
vb194 b194 0 0.00
m195 d195 g195 0 b195 xc1 w=1u l=1u sa=1u sb=1u
vd195 d195 0 1.00
vg195 g195 0 1.50
vb195 b195 0 -1.00
m196 d196 g196 0 b196 yc1_5 w=1u l=1u sa=1u sb=1u
vd196 d196 0 1.00
vg196 g196 0 1.50
vb196 b196 0 -1.00
m197 d197 g197 0 b197 xc1 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd197 d197 0 1.00
vg197 g197 0 1.50
vb197 b197 0 0.00
m198 d198 g198 0 b198 yc1_6 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd198 d198 0 1.00
vg198 g198 0 1.50
vb198 b198 0 0.00
m199 d199 g199 0 b199 xc2 w=1u l=0.5u sa=1u sb=1u
vd199 d199 0 1.00
vg199 g199 0 1.50
vb199 b199 0 0.00
m200 d200 g200 0 b200 yc2_1 w=1u l=0.5u sa=1u sb=1u
vd200 d200 0 1.00
vg200 g200 0 1.50
vb200 b200 0 0.00
m201 d201 g201 0 b201 xc2 w=1u l=1u sa=1u sb=1u
vd201 d201 0 1.00
vg201 g201 0 1.50
vb201 b201 0 0.00
m202 d202 g202 0 b202 yc2_2 w=1u l=1u sa=1u sb=1u
vd202 d202 0 1.00
vg202 g202 0 1.50
vb202 b202 0 0.00
m203 d203 g203 0 b203 xc2 w=5u l=2u sa=1u sb=1u
vd203 d203 0 1.00
vg203 g203 0 1.50
vb203 b203 0 0.00
m204 d204 g204 0 b204 yc2_3 w=5u l=2u sa=1u sb=1u
vd204 d204 0 1.00
vg204 g204 0 1.50
vb204 b204 0 0.00
m205 d205 g205 0 b205 xc2 w=1u l=1u sa=1u sb=1u
vd205 d205 0 -0.10
vg205 g205 0 -0.30
vb205 b205 0 0.00
m206 d206 g206 0 b206 yc2_4 w=1u l=1u sa=1u sb=1u
vd206 d206 0 -0.10
vg206 g206 0 -0.30
vb206 b206 0 0.00
m207 d207 g207 0 b207 xc3 w=1u l=0.15u sa=1u sb=1u
vd207 d207 0 1.00
vg207 g207 0 1.50
vb207 b207 0 0.00
m208 d208 g208 0 b208 yc3_1 w=1u l=0.15u sa=1u sb=1u
vd208 d208 0 1.00
vg208 g208 0 1.50
vb208 b208 0 0.00
m209 d209 g209 0 b209 xc3 w=1u l=1u sa=1u sb=1u
vd209 d209 0 1.00
vg209 g209 0 1.50
vb209 b209 0 0.00
m210 d210 g210 0 b210 yc3_2 w=1u l=1u sa=1u sb=1u
vd210 d210 0 1.00
vg210 g210 0 1.50
vb210 b210 0 0.00
m211 d211 g211 0 b211 xc3 w=10u l=1u sa=1u sb=1u
vd211 d211 0 1.00
vg211 g211 0 1.50
vb211 b211 0 0.00
m212 d212 g212 0 b212 yc3_3 w=10u l=1u sa=1u sb=1u
vd212 d212 0 1.00
vg212 g212 0 1.50
vb212 b212 0 0.00
m213 d213 g213 0 b213 xd1 w=10u l=1u sa=1u sb=1u
vd213 d213 0 1.00
vg213 g213 0 1.50
vb213 b213 0 0.00
m214 d214 g214 0 b214 yd1_1 w=10u l=1u sa=1u sb=1u
vd214 d214 0 1.00
vg214 g214 0 1.50
vb214 b214 0 0.00
m215 d215 g215 0 b215 xd1 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd215 d215 0 1.00
vg215 g215 0 1.50
vb215 b215 0 0.00
m216 d216 g216 0 b216 yd1_2 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd216 d216 0 1.00
vg216 g216 0 1.50
vb216 b216 0 0.00
m217 d217 g217 0 b217 xd1 w=10u l=2u sa=1u sb=1u
vd217 d217 0 1.00
vg217 g217 0 1.50
vb217 b217 0 0.00
m218 d218 g218 0 b218 yd1_3 w=10u l=2u sa=1u sb=1u
vd218 d218 0 1.00
vg218 g218 0 1.50
vb218 b218 0 0.00
m219 d219 g219 0 b219 xd1 w=1u l=0.15u sa=0.5u sb=0.5u
vd219 d219 0 1.00
vg219 g219 0 1.80
vb219 b219 0 -1.00
m220 d220 g220 0 b220 yd1_4 w=1u l=0.15u sa=0.5u sb=0.5u
vd220 d220 0 1.00
vg220 g220 0 1.80
vb220 b220 0 -1.00
m221 d221 g221 0 b221 xd1 w=10u l=1u sa=1u sb=1u
vd221 d221 0 0.05
vg221 g221 0 1.50
vb221 b221 0 0.50
m222 d222 g222 0 b222 yd1_5 w=10u l=1u sa=1u sb=1u
vd222 d222 0 0.05
vg222 g222 0 1.50
vb222 b222 0 0.50
m223 d223 g223 0 b223 xd1 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd223 d223 0 1.00
vg223 g223 0 1.50
vb223 b223 0 -1.00
m224 d224 g224 0 b224 yd1_6 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd224 d224 0 1.00
vg224 g224 0 1.50
vb224 b224 0 -1.00
m225 d225 g225 0 b225 xd2 w=1u l=0.5u sa=1u sb=1u
vd225 d225 0 1.00
vg225 g225 0 1.50
vb225 b225 0 0.00
m226 d226 g226 0 b226 yd2_1 w=1u l=0.5u sa=1u sb=1u
vd226 d226 0 1.00
vg226 g226 0 1.50
vb226 b226 0 0.00
m227 d227 g227 0 b227 xd2 w=10u l=1u sa=1u sb=1u
vd227 d227 0 1.00
vg227 g227 0 1.50
vb227 b227 0 0.00
m228 d228 g228 0 b228 yd2_2 w=10u l=1u sa=1u sb=1u
vd228 d228 0 1.00
vg228 g228 0 1.50
vb228 b228 0 0.00
m229 d229 g229 0 b229 xd2 w=1u l=1u sa=1u sb=1u
vd229 d229 0 1.00
vg229 g229 0 1.50
vb229 b229 0 -1.00
m230 d230 g230 0 b230 yd2_3 w=1u l=1u sa=1u sb=1u
vd230 d230 0 1.00
vg230 g230 0 1.50
vb230 b230 0 -1.00
m231 d231 g231 0 b231 xd3 w=10u l=1u sa=1u sb=1u delvto=0.05
vd231 d231 0 1.00
vg231 g231 0 1.50
vb231 b231 0 0.00
m232 d232 g232 0 b232 yd3_1 w=10u l=1u sa=1u sb=1u delvto=0.05
vd232 d232 0 1.00
vg232 g232 0 1.50
vb232 b232 0 0.00
m233 d233 g233 0 b233 xd3 w=10u l=1u sa=1u sb=1u m=3
vd233 d233 0 1.00
vg233 g233 0 1.50
vb233 b233 0 0.00
m234 d234 g234 0 b234 yd3_2 w=10u l=1u sa=1u sb=1u m=3
vd234 d234 0 1.00
vg234 g234 0 1.50
vb234 b234 0 0.00
m235 d235 g235 0 b235 xe1 w=10u l=0.15u sa=1u sb=1u
vd235 d235 0 1.00
vg235 g235 0 1.50
vb235 b235 0 0.00
m236 d236 g236 0 b236 ye1_1 w=10u l=0.15u sa=1u sb=1u
vd236 d236 0 1.00
vg236 g236 0 1.50
vb236 b236 0 0.00
m237 d237 g237 0 b237 xe1 w=10u l=0.5u sa=1u sb=1u
vd237 d237 0 1.00
vg237 g237 0 1.50
vb237 b237 0 0.00
m238 d238 g238 0 b238 ye1_2 w=10u l=0.5u sa=1u sb=1u
vd238 d238 0 1.00
vg238 g238 0 1.50
vb238 b238 0 0.00
m239 d239 g239 0 b239 xe1 w=10u l=1u sa=1u sb=1u
vd239 d239 0 1.00
vg239 g239 0 1.50
vb239 b239 0 0.00
m240 d240 g240 0 b240 ye1_3 w=10u l=1u sa=1u sb=1u
vd240 d240 0 1.00
vg240 g240 0 1.50
vb240 b240 0 0.00
m241 d241 g241 0 b241 xe1 w=10u l=5u sa=1u sb=1u
vd241 d241 0 1.00
vg241 g241 0 1.50
vb241 b241 0 0.00
m242 d242 g242 0 b242 ye1_4 w=10u l=5u sa=1u sb=1u
vd242 d242 0 1.00
vg242 g242 0 1.50
vb242 b242 0 0.00
m243 d243 g243 0 b243 xe1 w=10u l=1u sa=1u sb=1u
vd243 d243 0 0.05
vg243 g243 0 1.50
vb243 b243 0 0.50
m244 d244 g244 0 b244 ye1_5 w=10u l=1u sa=1u sb=1u
vd244 d244 0 0.05
vg244 g244 0 1.50
vb244 b244 0 0.50
m245 d245 g245 0 b245 xe1 w=10u l=1u sa=1u sb=1u
vd245 d245 0 -0.10
vg245 g245 0 -0.30
vb245 b245 0 0.00
m246 d246 g246 0 b246 ye1_6 w=10u l=1u sa=1u sb=1u
vd246 d246 0 -0.10
vg246 g246 0 -0.30
vb246 b246 0 0.00
m247 d247 g247 0 b247 xe2 w=10u l=0.15u sa=1u sb=1u
vd247 d247 0 1.00
vg247 g247 0 1.50
vb247 b247 0 0.00
m248 d248 g248 0 b248 ye2_1 w=10u l=0.15u sa=1u sb=1u
vd248 d248 0 1.00
vg248 g248 0 1.50
vb248 b248 0 0.00
m249 d249 g249 0 b249 xe2 w=10u l=0.5u sa=1u sb=1u
vd249 d249 0 1.00
vg249 g249 0 1.50
vb249 b249 0 0.00
m250 d250 g250 0 b250 ye2_2 w=10u l=0.5u sa=1u sb=1u
vd250 d250 0 1.00
vg250 g250 0 1.50
vb250 b250 0 0.00
m251 d251 g251 0 b251 xe2 w=10u l=1u sa=1u sb=1u
vd251 d251 0 1.00
vg251 g251 0 1.50
vb251 b251 0 0.00
m252 d252 g252 0 b252 ye2_3 w=10u l=1u sa=1u sb=1u
vd252 d252 0 1.00
vg252 g252 0 1.50
vb252 b252 0 0.00
m253 d253 g253 0 b253 xe2 w=10u l=5u sa=1u sb=1u
vd253 d253 0 1.00
vg253 g253 0 1.50
vb253 b253 0 0.00
m254 d254 g254 0 b254 ye2_4 w=10u l=5u sa=1u sb=1u
vd254 d254 0 1.00
vg254 g254 0 1.50
vb254 b254 0 0.00
m255 d255 g255 0 b255 xe2 w=10u l=0.15u sa=1u sb=1u
vd255 d255 0 1.00
vg255 g255 0 1.80
vb255 b255 0 -1.00
m256 d256 g256 0 b256 ye2_5 w=10u l=0.15u sa=1u sb=1u
vd256 d256 0 1.00
vg256 g256 0 1.80
vb256 b256 0 -1.00
m257 d257 g257 0 b257 xe2 w=10u l=1u sa=1u sb=1u
vd257 d257 0 -0.10
vg257 g257 0 -0.30
vb257 b257 0 0.00
m258 d258 g258 0 b258 ye2_6 w=10u l=1u sa=1u sb=1u
vd258 d258 0 -0.10
vg258 g258 0 -0.30
vb258 b258 0 0.00
m259 d259 g259 0 b259 xe3 w=10u l=0.15u sa=1u sb=1u
vd259 d259 0 1.00
vg259 g259 0 1.50
vb259 b259 0 0.00
m260 d260 g260 0 b260 ye3_1 w=10u l=0.15u sa=1u sb=1u
vd260 d260 0 1.00
vg260 g260 0 1.50
vb260 b260 0 0.00
m261 d261 g261 0 b261 xe3 w=10u l=1u sa=1u sb=1u
vd261 d261 0 1.00
vg261 g261 0 1.50
vb261 b261 0 0.00
m262 d262 g262 0 b262 ye3_2 w=10u l=1u sa=1u sb=1u
vd262 d262 0 1.00
vg262 g262 0 1.50
vb262 b262 0 0.00
m263 d263 g263 0 b263 xe3 w=10u l=5u sa=1u sb=1u
vd263 d263 0 1.00
vg263 g263 0 1.50
vb263 b263 0 0.00
m264 d264 g264 0 b264 ye3_3 w=10u l=5u sa=1u sb=1u
vd264 d264 0 1.00
vg264 g264 0 1.50
vb264 b264 0 0.00
m265 d265 g265 0 b265 xe4 w=10u l=0.15u sa=1u sb=1u
vd265 d265 0 1.00
vg265 g265 0 1.50
vb265 b265 0 0.00
m266 d266 g266 0 b266 ye4_1 w=10u l=0.15u sa=1u sb=1u
vd266 d266 0 1.00
vg266 g266 0 1.50
vb266 b266 0 0.00
m267 d267 g267 0 b267 xe4 w=10u l=0.5u sa=1u sb=1u
vd267 d267 0 1.00
vg267 g267 0 1.50
vb267 b267 0 0.00
m268 d268 g268 0 b268 ye4_2 w=10u l=0.5u sa=1u sb=1u
vd268 d268 0 1.00
vg268 g268 0 1.50
vb268 b268 0 0.00
m269 d269 g269 0 b269 xe4 w=10u l=1u sa=1u sb=1u
vd269 d269 0 1.00
vg269 g269 0 1.50
vb269 b269 0 0.00
m270 d270 g270 0 b270 ye4_3 w=10u l=1u sa=1u sb=1u
vd270 d270 0 1.00
vg270 g270 0 1.50
vb270 b270 0 0.00
m271 d271 g271 0 b271 xe4 w=10u l=5u sa=1u sb=1u
vd271 d271 0 1.00
vg271 g271 0 1.50
vb271 b271 0 0.00
m272 d272 g272 0 b272 ye4_4 w=10u l=5u sa=1u sb=1u
vd272 d272 0 1.00
vg272 g272 0 1.50
vb272 b272 0 0.00
m273 d273 g273 0 b273 xe5 w=10u l=0.15u sa=1u sb=1u
vd273 d273 0 1.00
vg273 g273 0 1.50
vb273 b273 0 0.00
m274 d274 g274 0 b274 ye5_1 w=10u l=0.15u sa=1u sb=1u
vd274 d274 0 1.00
vg274 g274 0 1.50
vb274 b274 0 0.00
m275 d275 g275 0 b275 xe5 w=10u l=0.5u sa=1u sb=1u
vd275 d275 0 1.00
vg275 g275 0 1.50
vb275 b275 0 0.00
m276 d276 g276 0 b276 ye5_2 w=10u l=0.5u sa=1u sb=1u
vd276 d276 0 1.00
vg276 g276 0 1.50
vb276 b276 0 0.00
m277 d277 g277 0 b277 xe5 w=10u l=1u sa=1u sb=1u
vd277 d277 0 1.00
vg277 g277 0 1.50
vb277 b277 0 0.00
m278 d278 g278 0 b278 ye5_3 w=10u l=1u sa=1u sb=1u
vd278 d278 0 1.00
vg278 g278 0 1.50
vb278 b278 0 0.00
m279 d279 g279 0 b279 xe5 w=10u l=2u sa=1u sb=1u
vd279 d279 0 1.00
vg279 g279 0 1.50
vb279 b279 0 0.00
m280 d280 g280 0 b280 ye5_4 w=10u l=2u sa=1u sb=1u
vd280 d280 0 1.00
vg280 g280 0 1.50
vb280 b280 0 0.00
m281 d281 g281 0 b281 xe6 w=1u l=0.5u sa=1u sb=1u
vd281 d281 0 1.00
vg281 g281 0 1.50
vb281 b281 0 0.00
m282 d282 g282 0 b282 ye6_1 w=1u l=0.5u sa=1u sb=1u
vd282 d282 0 1.00
vg282 g282 0 1.50
vb282 b282 0 0.00
m283 d283 g283 0 b283 xe6 w=5u l=0.5u sa=1u sb=1u
vd283 d283 0 1.00
vg283 g283 0 1.50
vb283 b283 0 0.00
m284 d284 g284 0 b284 ye6_2 w=5u l=0.5u sa=1u sb=1u
vd284 d284 0 1.00
vg284 g284 0 1.50
vb284 b284 0 0.00
m285 d285 g285 0 b285 xe6 w=1u l=1u sa=1u sb=1u
vd285 d285 0 1.00
vg285 g285 0 1.50
vb285 b285 0 0.00
m286 d286 g286 0 b286 ye6_3 w=1u l=1u sa=1u sb=1u
vd286 d286 0 1.00
vg286 g286 0 1.50
vb286 b286 0 0.00
m287 d287 g287 0 b287 xe6 w=5u l=2u sa=1u sb=1u
vd287 d287 0 1.00
vg287 g287 0 1.50
vb287 b287 0 0.00
m288 d288 g288 0 b288 ye6_4 w=5u l=2u sa=1u sb=1u
vd288 d288 0 1.00
vg288 g288 0 1.50
vb288 b288 0 0.00
m289 d289 g289 0 b289 xe7 w=1u l=0.5u sa=1u sb=1u
vd289 d289 0 1.00
vg289 g289 0 1.50
vb289 b289 0 0.00
m290 d290 g290 0 b290 ye7_1 w=1u l=0.5u sa=1u sb=1u
vd290 d290 0 1.00
vg290 g290 0 1.50
vb290 b290 0 0.00
m291 d291 g291 0 b291 xe7 w=5u l=0.5u sa=1u sb=1u
vd291 d291 0 1.00
vg291 g291 0 1.50
vb291 b291 0 0.00
m292 d292 g292 0 b292 ye7_2 w=5u l=0.5u sa=1u sb=1u
vd292 d292 0 1.00
vg292 g292 0 1.50
vb292 b292 0 0.00
m293 d293 g293 0 b293 xe7 w=1u l=1u sa=1u sb=1u
vd293 d293 0 1.00
vg293 g293 0 1.50
vb293 b293 0 0.00
m294 d294 g294 0 b294 ye7_3 w=1u l=1u sa=1u sb=1u
vd294 d294 0 1.00
vg294 g294 0 1.50
vb294 b294 0 0.00
m295 d295 g295 0 b295 xe7 w=5u l=2u sa=1u sb=1u
vd295 d295 0 1.00
vg295 g295 0 1.50
vb295 b295 0 0.00
m296 d296 g296 0 b296 ye7_4 w=5u l=2u sa=1u sb=1u
vd296 d296 0 1.00
vg296 g296 0 1.50
vb296 b296 0 0.00
m297 d297 g297 0 b297 xe8 w=1u l=0.5u sa=1u sb=1u
vd297 d297 0 1.00
vg297 g297 0 1.50
vb297 b297 0 0.00
m298 d298 g298 0 b298 ye8_1 w=1u l=0.5u sa=1u sb=1u
vd298 d298 0 1.00
vg298 g298 0 1.50
vb298 b298 0 0.00
m299 d299 g299 0 b299 xe8 w=5u l=0.5u sa=1u sb=1u
vd299 d299 0 1.00
vg299 g299 0 1.50
vb299 b299 0 0.00
m300 d300 g300 0 b300 ye8_2 w=5u l=0.5u sa=1u sb=1u
vd300 d300 0 1.00
vg300 g300 0 1.50
vb300 b300 0 0.00
m301 d301 g301 0 b301 xe8 w=1u l=1u sa=1u sb=1u
vd301 d301 0 1.00
vg301 g301 0 1.50
vb301 b301 0 0.00
m302 d302 g302 0 b302 ye8_3 w=1u l=1u sa=1u sb=1u
vd302 d302 0 1.00
vg302 g302 0 1.50
vb302 b302 0 0.00
m303 d303 g303 0 b303 xe8 w=5u l=2u sa=1u sb=1u
vd303 d303 0 1.00
vg303 g303 0 1.50
vb303 b303 0 0.00
m304 d304 g304 0 b304 ye8_4 w=5u l=2u sa=1u sb=1u
vd304 d304 0 1.00
vg304 g304 0 1.50
vb304 b304 0 0.00
m305 d305 g305 0 b305 xe9 w=1u l=0.15u sa=1u sb=1u
vd305 d305 0 1.00
vg305 g305 0 1.50
vb305 b305 0 0.00
m306 d306 g306 0 b306 ye9_1 w=1u l=0.15u sa=1u sb=1u
vd306 d306 0 1.00
vg306 g306 0 1.50
vb306 b306 0 0.00
m307 d307 g307 0 b307 xe9 w=1u l=1u sa=1u sb=1u
vd307 d307 0 1.00
vg307 g307 0 1.50
vb307 b307 0 0.00
m308 d308 g308 0 b308 ye9_2 w=1u l=1u sa=1u sb=1u
vd308 d308 0 1.00
vg308 g308 0 1.50
vb308 b308 0 0.00
m309 d309 g309 0 b309 xe9 w=10u l=1u sa=1u sb=1u
vd309 d309 0 1.00
vg309 g309 0 1.50
vb309 b309 0 0.00
m310 d310 g310 0 b310 ye9_3 w=10u l=1u sa=1u sb=1u
vd310 d310 0 1.00
vg310 g310 0 1.50
vb310 b310 0 0.00
m311 d311 g311 0 b311 xe9 w=10u l=5u sa=1u sb=1u
vd311 d311 0 1.00
vg311 g311 0 1.50
vb311 b311 0 0.00
m312 d312 g312 0 b312 ye9_4 w=10u l=5u sa=1u sb=1u
vd312 d312 0 1.00
vg312 g312 0 1.50
vb312 b312 0 0.00
m313 d313 g313 0 b313 xe10 w=1u l=0.5u sa=1u sb=1u
vd313 d313 0 1.00
vg313 g313 0 1.50
vb313 b313 0 0.00
m314 d314 g314 0 b314 ye10_1 w=1u l=0.5u sa=1u sb=1u
vd314 d314 0 1.00
vg314 g314 0 1.50
vb314 b314 0 0.00
m315 d315 g315 0 b315 xe10 w=10u l=1u sa=1u sb=1u
vd315 d315 0 1.00
vg315 g315 0 1.50
vb315 b315 0 0.00
m316 d316 g316 0 b316 ye10_2 w=10u l=1u sa=1u sb=1u
vd316 d316 0 1.00
vg316 g316 0 1.50
vb316 b316 0 0.00
m317 d317 g317 0 b317 xe10 w=1u l=1u sa=1u sb=1u
vd317 d317 0 1.00
vg317 g317 0 1.50
vb317 b317 0 0.00
m318 d318 g318 0 b318 ye10_3 w=1u l=1u sa=1u sb=1u
vd318 d318 0 1.00
vg318 g318 0 1.50
vb318 b318 0 0.00
m319 d319 g319 0 b319 xe11 w=10u l=0.5u sa=1u sb=1u
vd319 d319 0 1.00
vg319 g319 0 1.50
vb319 b319 0 0.00
m320 d320 g320 0 b320 ye11_1 w=10u l=0.5u sa=1u sb=1u
vd320 d320 0 1.00
vg320 g320 0 1.50
vb320 b320 0 0.00
m321 d321 g321 0 b321 xe11 w=10u l=1u sa=1u sb=1u
vd321 d321 0 1.00
vg321 g321 0 1.50
vb321 b321 0 0.00
m322 d322 g322 0 b322 ye11_2 w=10u l=1u sa=1u sb=1u
vd322 d322 0 1.00
vg322 g322 0 1.50
vb322 b322 0 0.00
m323 d323 g323 0 b323 xe11 w=10u l=5u sa=1u sb=1u
vd323 d323 0 1.00
vg323 g323 0 1.50
vb323 b323 0 0.00
m324 d324 g324 0 b324 ye11_3 w=10u l=5u sa=1u sb=1u
vd324 d324 0 1.00
vg324 g324 0 1.50
vb324 b324 0 0.00
m325 d325 g325 0 b325 xe11 w=10u l=1u sa=1u sb=1u
vd325 d325 0 0.05
vg325 g325 0 1.50
vb325 b325 0 0.50
m326 d326 g326 0 b326 ye11_4 w=10u l=1u sa=1u sb=1u
vd326 d326 0 0.05
vg326 g326 0 1.50
vb326 b326 0 0.50
m327 d327 g327 0 b327 xe12 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd327 d327 0 1.00
vg327 g327 0 1.50
vb327 b327 0 0.00
m328 d328 g328 0 b328 ye12_1 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd328 d328 0 1.00
vg328 g328 0 1.50
vb328 b328 0 0.00
m329 d329 g329 0 b329 xe12 w=10u l=1u sa=1u sb=1u nf=4 sd=0.5u
vd329 d329 0 1.00
vg329 g329 0 1.50
vb329 b329 0 0.00
m330 d330 g330 0 b330 ye12_2 w=10u l=1u sa=1u sb=1u nf=4 sd=0.5u
vd330 d330 0 1.00
vg330 g330 0 1.50
vb330 b330 0 0.00
m331 d331 g331 0 b331 xe12 w=4u l=1u sa=1u sb=1u nf=2 sd=1u
vd331 d331 0 1.00
vg331 g331 0 1.50
vb331 b331 0 0.00
m332 d332 g332 0 b332 ye12_3 w=4u l=1u sa=1u sb=1u nf=2 sd=1u
vd332 d332 0 1.00
vg332 g332 0 1.50
vb332 b332 0 0.00
m333 d333 g333 0 b333 xe13 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd333 d333 0 1.00
vg333 g333 0 1.50
vb333 b333 0 0.00
m334 d334 g334 0 b334 ye13_1 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd334 d334 0 1.00
vg334 g334 0 1.50
vb334 b334 0 0.00
m335 d335 g335 0 b335 xe13 w=4u l=1u sa=1u sb=1u nf=2 sd=1u
vd335 d335 0 1.00
vg335 g335 0 1.50
vb335 b335 0 0.00
m336 d336 g336 0 b336 ye13_2 w=4u l=1u sa=1u sb=1u nf=2 sd=1u
vd336 d336 0 1.00
vg336 g336 0 1.50
vb336 b336 0 0.00
m337 d337 g337 0 b337 xe14 w=10u l=0.15u sa=1u sb=1u
vd337 d337 0 1.00
vg337 g337 0 1.50
vb337 b337 0 0.00
m338 d338 g338 0 b338 ye14_1 w=10u l=0.15u sa=1u sb=1u
vd338 d338 0 1.00
vg338 g338 0 1.50
vb338 b338 0 0.00
m339 d339 g339 0 b339 xe14 w=10u l=0.5u sa=1u sb=1u
vd339 d339 0 1.00
vg339 g339 0 1.50
vb339 b339 0 0.00
m340 d340 g340 0 b340 ye14_2 w=10u l=0.5u sa=1u sb=1u
vd340 d340 0 1.00
vg340 g340 0 1.50
vb340 b340 0 0.00
m341 d341 g341 0 b341 xe14 w=10u l=1u sa=1u sb=1u
vd341 d341 0 1.00
vg341 g341 0 1.50
vb341 b341 0 0.00
m342 d342 g342 0 b342 ye14_3 w=10u l=1u sa=1u sb=1u
vd342 d342 0 1.00
vg342 g342 0 1.50
vb342 b342 0 0.00
m343 d343 g343 0 b343 xe14 w=10u l=0.5u sa=1u sb=1u
vd343 d343 0 1.00
vg343 g343 0 1.50
vb343 b343 0 -1.00
m344 d344 g344 0 b344 ye14_4 w=10u l=0.5u sa=1u sb=1u
vd344 d344 0 1.00
vg344 g344 0 1.50
vb344 b344 0 -1.00
m345 d345 g345 0 b345 xe15 w=10u l=1u sa=1u sb=1u delvto=0.05
vd345 d345 0 1.00
vg345 g345 0 1.50
vb345 b345 0 0.00
m346 d346 g346 0 b346 ye15_1 w=10u l=1u sa=1u sb=1u delvto=0.05
vd346 d346 0 1.00
vg346 g346 0 1.50
vb346 b346 0 0.00
m347 d347 g347 0 b347 xe15 w=10u l=1u sa=1u sb=1u m=3
vd347 d347 0 1.00
vg347 g347 0 1.50
vb347 b347 0 0.00
m348 d348 g348 0 b348 ye15_2 w=10u l=1u sa=1u sb=1u m=3
vd348 d348 0 1.00
vg348 g348 0 1.50
vb348 b348 0 0.00
m349 d349 g349 0 b349 xe15 w=10u l=2u sa=1u sb=1u m=3
vd349 d349 0 1.00
vg349 g349 0 1.50
vb349 b349 0 0.00
m350 d350 g350 0 b350 ye15_3 w=10u l=2u sa=1u sb=1u m=3
vd350 d350 0 1.00
vg350 g350 0 1.50
vb350 b350 0 0.00
m351 d351 g351 0 b351 xf1 w=1u l=0.5u sa=1u sb=1u
vd351 d351 0 -1.00
vg351 g351 0 -1.50
vb351 b351 0 -0.00
m352 d352 g352 0 b352 yf1_1 w=1u l=0.5u sa=1u sb=1u
vd352 d352 0 -1.00
vg352 g352 0 -1.50
vb352 b352 0 -0.00
m353 d353 g353 0 b353 xf1 w=1u l=1u sa=1u sb=1u
vd353 d353 0 -1.00
vg353 g353 0 -1.50
vb353 b353 0 -0.00
m354 d354 g354 0 b354 yf1_2 w=1u l=1u sa=1u sb=1u
vd354 d354 0 -1.00
vg354 g354 0 -1.50
vb354 b354 0 -0.00
m355 d355 g355 0 b355 xf1 w=10u l=1u sa=1u sb=1u
vd355 d355 0 -1.00
vg355 g355 0 -1.50
vb355 b355 0 -0.00
m356 d356 g356 0 b356 yf1_3 w=10u l=1u sa=1u sb=1u
vd356 d356 0 -1.00
vg356 g356 0 -1.50
vb356 b356 0 -0.00
m357 d357 g357 0 b357 xf1 w=10u l=2u sa=1u sb=1u
vd357 d357 0 -1.00
vg357 g357 0 -1.50
vb357 b357 0 -0.00
m358 d358 g358 0 b358 yf1_4 w=10u l=2u sa=1u sb=1u
vd358 d358 0 -1.00
vg358 g358 0 -1.50
vb358 b358 0 -0.00
m359 d359 g359 0 b359 xf1 w=1u l=1u sa=1u sb=1u
vd359 d359 0 0.10
vg359 g359 0 0.30
vb359 b359 0 -0.00
m360 d360 g360 0 b360 yf1_5 w=1u l=1u sa=1u sb=1u
vd360 d360 0 0.10
vg360 g360 0 0.30
vb360 b360 0 -0.00
m361 d361 g361 0 b361 xf2 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd361 d361 0 -1.00
vg361 g361 0 -1.50
vb361 b361 0 -0.00
m362 d362 g362 0 b362 yf2_1 w=10u l=1u sa=1u sb=1u nf=2 sd=1u
vd362 d362 0 -1.00
vg362 g362 0 -1.50
vb362 b362 0 -0.00
m363 d363 g363 0 b363 xf2 w=10u l=0.5u sa=1u sb=1u
vd363 d363 0 -1.00
vg363 g363 0 -1.50
vb363 b363 0 -0.00
m364 d364 g364 0 b364 yf2_2 w=10u l=0.5u sa=1u sb=1u
vd364 d364 0 -1.00
vg364 g364 0 -1.50
vb364 b364 0 -0.00
m365 d365 g365 0 b365 xf2 w=10u l=1u sa=1u sb=1u
vd365 d365 0 -1.00
vg365 g365 0 -1.50
vb365 b365 0 1.00
m366 d366 g366 0 b366 yf2_3 w=10u l=1u sa=1u sb=1u
vd366 d366 0 -1.00
vg366 g366 0 -1.50
vb366 b366 0 1.00
m367 d367 g367 0 b367 xg1 w=10u l=0.5u sa=1u sb=1u
vd367 d367 0 1.00
vg367 g367 0 1.50
vb367 b367 0 0.00
m368 d368 g368 0 b368 yg1_1 w=10u l=0.5u sa=1u sb=1u
vd368 d368 0 1.00
vg368 g368 0 1.50
vb368 b368 0 0.00
m369 d369 g369 0 b369 xg1 w=10u l=1u sa=1u sb=1u
vd369 d369 0 1.00
vg369 g369 0 1.50
vb369 b369 0 0.00
m370 d370 g370 0 b370 yg1_2 w=10u l=1u sa=1u sb=1u
vd370 d370 0 1.00
vg370 g370 0 1.50
vb370 b370 0 0.00
m371 d371 g371 0 b371 xg1 w=10u l=2u sa=1u sb=1u
vd371 d371 0 1.00
vg371 g371 0 1.50
vb371 b371 0 0.00
m372 d372 g372 0 b372 yg1_3 w=10u l=2u sa=1u sb=1u
vd372 d372 0 1.00
vg372 g372 0 1.50
vb372 b372 0 0.00
m373 d373 g373 0 b373 xg1 w=10u l=1u sa=1u sb=1u
vd373 d373 0 0.05
vg373 g373 0 1.50
vb373 b373 0 0.50
m374 d374 g374 0 b374 yg1_4 w=10u l=1u sa=1u sb=1u
vd374 d374 0 0.05
vg374 g374 0 1.50
vb374 b374 0 0.50
