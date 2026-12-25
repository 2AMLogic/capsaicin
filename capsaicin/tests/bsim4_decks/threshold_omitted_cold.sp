* BSIM4.5.0 threshold voltage on a card that omits k1, k2 or vth0, at -40 C: the oracle gives a card that
* writes k2 alone k1 = 0.53 V^0.5, and one that writes k1 alone k2 = -0.0186 V, each with a warning, and
* the geometry terms of the omitted coefficient move nothing; a card that writes neither takes the pair
* (2.2.8) to (2.2.12) derive from ndep, nsub, xt, vbm and toxe, geometry terms included; and a card that
* omits vth0 takes it from the flat-band voltage, as vfb + phis + k1 sqrt(phis) at tnom, with vfb as written
* or at -1 V when the card omits that too, on either release line.
* Every `o_` card omits a value and sits beside the `c_` control that writes what the oracle gives it, on
* the `body` card of threshold_terms.sp at k2 = 0.3: at five biases in the linear region, in saturation and
* in subthreshold, at zero, at a reverse and at a forward body bias, and in the deep reverse body bias
* where the derived pair saturates (at -60 V the oracle's printed conductances are its own roundoff, so
* the eight quantities are held to -20 V and the five operating-point quantities to -60 V); with lk1 and lk2, with toxm, on the 4.6 line, on a p-channel card at
* the mirrored biases, on a short and narrow device on two fingers with m = 3, under delvto, under stress,
* at mobmod = 2, with another doping, `phin` and tnom, and for the derived pair at vbm of -5, -10 and -40 V,
* with nsub, xt, ndep and the length term of vbm.
* reltol: 2e-4
.temp -40
.model o_k1 nmos level=54 version=4.5 vth0=0.3 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k1 nmos level=54 version=4.5 vth0=0.3 k1=0.53 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k1l nmos level=54 version=4.5 vth0=0.3 k2=0.3 lk1=0.1 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k1l nmos level=54 version=4.5 vth0=0.3 k1=0.53 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k1p pmos level=54 version=4.5 vth0=-0.3 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k1p pmos level=54 version=4.5 vth0=-0.3 k1=0.53 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k1m nmos level=54 version=4.5 vth0=0.3 k2=0.3 toxm=3e-9 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k1m nmos level=54 version=4.5 vth0=0.3 k1=0.53 k2=0.3 toxm=3e-9 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k146 nmos level=54 version=4.6 vth0=0.3 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k146 nmos level=54 version=4.6 vth0=0.3 k1=0.53 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k1g nmos level=54 version=4.5 vth0=0.3 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k1g nmos level=54 version=4.5 vth0=0.3 k1=0.53 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k1d nmos level=54 version=4.5 vth0=0.3 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k1d nmos level=54 version=4.5 vth0=0.3 k1=0.53 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k1v nmos level=54 version=4.5 vfb=-0.9 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k1v nmos level=54 version=4.5 vth0=0.401222160588 vfb=-0.9 k1=0.53 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k1f nmos level=54 version=4.5 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k1f nmos level=54 version=4.5 vth0=0.301222160588 vfb=-1 k1=0.53 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k1w nmos level=54 version=4.5 k2=0.3 lvfb=1 wvfb=2 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k1w nmos level=54 version=4.5 vth0=0.301222160588 vfb=-1 k1=0.53 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k2 nmos level=54 version=4.5 vth0=0.3 k1=0.275 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k2 nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=-0.0186 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k2l nmos level=54 version=4.5 vth0=0.3 k1=0.275 lk2=0.01 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k2l nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=-0.0186 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k2s nmos level=54 version=4.5 vth0=0.3 k1=0.05 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k2s nmos level=54 version=4.5 vth0=0.3 k1=0.05 k2=-0.0186 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k2p pmos level=54 version=4.5 vth0=-0.3 k1=0.275 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k2p pmos level=54 version=4.5 vth0=-0.3 k1=0.275 k2=-0.0186 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k2m nmos level=54 version=4.5 vth0=0.3 k1=0.275 toxm=3e-9 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k2m nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=-0.0186 toxm=3e-9 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k2g nmos level=54 version=4.5 vth0=0.3 k1=0.275 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k2g nmos level=54 version=4.5 vth0=0.3 k1=0.275 k2=-0.0186 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_k2v nmos level=54 version=4.5 vfb=-0.9 k1=0.275 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_k2v nmos level=54 version=4.5 vth0=0.170169714399 vfb=-0.9 k1=0.275 k2=-0.0186 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_v nmos level=54 version=4.5 vfb=-0.9 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_v nmos level=54 version=4.5 vth0=0.170169714399 vfb=-0.9 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_vf nmos level=54 version=4.5 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_vf nmos level=54 version=4.5 vth0=0.0701697143992 vfb=-1 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_v46 nmos level=54 version=4.6 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_v46 nmos level=54 version=4.6 vth0=0.0701697143992 vfb=-1 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_vp pmos level=54 version=4.5 vfb=-0.9 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_vp pmos level=54 version=4.5 vth0=-0.170169714399 vfb=-0.9 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_vn nmos level=54 version=4.5 vfb=-0.9 k1=0.275 k2=0.3 ndep=5e16 phin=0.2 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_vn nmos level=54 version=4.5 vth0=0.362874365348 vfb=-0.9 k1=0.275 k2=0.3 ndep=5e16 phin=0.2 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_vt nmos level=54 version=4.5 vfb=-0.9 k1=0.275 k2=0.3 tnom=125 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_vt nmos level=54 version=4.5 vth0=0.0851256411714 vfb=-0.9 k1=0.275 k2=0.3 tnom=125 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_vl nmos level=54 version=4.5 vfb=-0.9 k1=0.275 k2=0.3 lk1=0.1 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_vl nmos level=54 version=4.5 vth0=0.260778516826 vfb=-0.9 k1=0.375 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_vlv nmos level=54 version=4.5 vfb=-0.9 k1=0.275 k2=0.3 lvth0=0.05 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_vlv nmos level=54 version=4.5 vth0=0.170169714399 vfb=-0.9 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_vd nmos level=54 version=4.5 vfb=-0.9 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_vd nmos level=54 version=4.5 vth0=0.170169714399 vfb=-0.9 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_vm nmos level=54 version=4.5 vfb=-0.9 k1=0.275 k2=0.3 mobmod=2 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_vm nmos level=54 version=4.5 vth0=0.170169714399 vfb=-0.9 k1=0.275 k2=0.3 mobmod=2 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_vg nmos level=54 version=4.5 vfb=-0.9 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_vg nmos level=54 version=4.5 vth0=0.170169714399 vfb=-0.9 k1=0.275 k2=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_b nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_b nmos level=54 version=4.5 vth0=0.3 k1=0.508714099705 k2=-0.0883693675037 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_b10 nmos level=54 version=4.5 vth0=0.3 vbm=-10 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_b10 nmos level=54 version=4.5 vth0=0.3 vbm=-10 k1=0.275778990842 k2=-0.0171061888947 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_b40 nmos level=54 version=4.5 vth0=0.3 vbm=-40 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_b40 nmos level=54 version=4.5 vth0=0.3 vbm=-40 k1=0.204540233094 k2=-0.00323235054038 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_b5 nmos level=54 version=4.5 vth0=0.3 vbm=-5 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_b5 nmos level=54 version=4.5 vth0=0.3 vbm=-5 k1=0.369823218586 k2=-0.0428128320664 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bn nmos level=54 version=4.5 vth0=0.3 nsub=1e17 vbm=-40 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bn nmos level=54 version=4.5 vth0=0.3 nsub=1e17 vbm=-40 k1=0.234449950046 k2=-0.00185570227027 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bx nmos level=54 version=4.5 vth0=0.3 xt=3e-7 vbm=-40 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bx nmos level=54 version=4.5 vth0=0.3 xt=3e-7 vbm=-40 k1=0.283361369543 k2=-0.00940072742104 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bd nmos level=54 version=4.5 vth0=0.3 ndep=5e17 vbm=-40 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bd nmos level=54 version=4.5 vth0=0.3 ndep=5e17 vbm=-40 k1=0.443080592843 k2=-0.0218925380984 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bl nmos level=54 version=4.5 vth0=0.3 lvbm=-37 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bl nmos level=54 version=4.5 vth0=0.3 vbm=-40 k1=0.204540233094 k2=-0.00323235054038 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bw nmos level=54 version=4.5 vth0=0.3 lvbm=-37 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bw nmos level=54 version=4.5 vth0=0.3 vbm=-6.7 k1=0.321294229389 k2=-0.0288169706183 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bp pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bp pmos level=54 version=4.5 vth0=-0.3 k1=0.508714099705 k2=-0.0883693675037 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_b46 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_b46 nmos level=54 version=4.6 vth0=0.3 k1=0.508714099705 k2=-0.0883693675037 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bv0 nmos level=54 version=4.5 vfb=-0.9 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bv0 nmos level=54 version=4.5 vfb=-0.9 k1=0.508714099705 k2=-0.0883693675037 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bf nmos level=54 version=4.5 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bf nmos level=54 version=4.5 vth0=0.281935261245 vfb=-1 k1=0.508714099705 k2=-0.0883693675037 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bm nmos level=54 version=4.5 vth0=0.3 toxm=3e-9 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bm nmos level=54 version=4.5 vth0=0.3 toxm=3e-9 k1=0.508714099705 k2=-0.0883693675037 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bt nmos level=54 version=4.5 vth0=0.3 tnom=125 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bt nmos level=54 version=4.5 vth0=0.3 tnom=125 k1=0.506695599848 k2=-0.0887117256404 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bg nmos level=54 version=4.5 vth0=0.3 k1=0.508714099705 k2=-0.0883693675037 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bs nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bs nmos level=54 version=4.5 vth0=0.3 k1=0.508714099705 k2=-0.0883693675037 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bm2 nmos level=54 version=4.5 vth0=0.3 mobmod=2 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bm2 nmos level=54 version=4.5 vth0=0.3 mobmod=2 k1=0.508714099705 k2=-0.0883693675037 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model o_bdv nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model c_bdv nmos level=54 version=4.5 vth0=0.3 k1=0.508714099705 k2=-0.0883693675037 toxe=4e-9 u0=0.04 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
m1 d1 g1 0 0 o_k1 w=1u l=1u
vg1 g1 0 1.5
vd1 d1 0 1.5
m2 d2 g2 0 0 o_k1 w=1u l=1u
vg2 g2 0 1.5
vd2 d2 0 0.05
m3 d3 g3 0 0 o_k1 w=1u l=1u
vg3 g3 0 0.1
vd3 d3 0 1.5
m4 d4 g4 0 b4 o_k1 w=1u l=1u
vg4 g4 0 1.5
vd4 d4 0 1.5
vb4 b4 0 -1
m5 d5 g5 0 b5 o_k1 w=1u l=1u
vg5 g5 0 3
vd5 d5 0 0.05
vb5 b5 0 0.5
m6 d6 g6 0 0 c_k1 w=1u l=1u
vg6 g6 0 1.5
vd6 d6 0 1.5
m7 d7 g7 0 0 c_k1 w=1u l=1u
vg7 g7 0 1.5
vd7 d7 0 0.05
m8 d8 g8 0 0 c_k1 w=1u l=1u
vg8 g8 0 0.1
vd8 d8 0 1.5
m9 d9 g9 0 b9 c_k1 w=1u l=1u
vg9 g9 0 1.5
vd9 d9 0 1.5
vb9 b9 0 -1
m10 d10 g10 0 b10 c_k1 w=1u l=1u
vg10 g10 0 3
vd10 d10 0 0.05
vb10 b10 0 0.5
m11 d11 g11 0 0 o_k1l w=1u l=1u
vg11 g11 0 1.5
vd11 d11 0 1.5
m12 d12 g12 0 0 o_k1l w=1u l=1u
vg12 g12 0 1.5
vd12 d12 0 0.05
m13 d13 g13 0 0 o_k1l w=1u l=1u
vg13 g13 0 0.1
vd13 d13 0 1.5
m14 d14 g14 0 b14 o_k1l w=1u l=1u
vg14 g14 0 1.5
vd14 d14 0 1.5
vb14 b14 0 -1
m15 d15 g15 0 b15 o_k1l w=1u l=1u
vg15 g15 0 3
vd15 d15 0 0.05
vb15 b15 0 0.5
m16 d16 g16 0 0 c_k1l w=1u l=1u
vg16 g16 0 1.5
vd16 d16 0 1.5
m17 d17 g17 0 0 c_k1l w=1u l=1u
vg17 g17 0 1.5
vd17 d17 0 0.05
m18 d18 g18 0 0 c_k1l w=1u l=1u
vg18 g18 0 0.1
vd18 d18 0 1.5
m19 d19 g19 0 b19 c_k1l w=1u l=1u
vg19 g19 0 1.5
vd19 d19 0 1.5
vb19 b19 0 -1
m20 d20 g20 0 b20 c_k1l w=1u l=1u
vg20 g20 0 3
vd20 d20 0 0.05
vb20 b20 0 0.5
m21 d21 g21 0 0 o_k1p w=1u l=1u
vg21 g21 0 -1.5
vd21 d21 0 -1.5
m22 d22 g22 0 0 o_k1p w=1u l=1u
vg22 g22 0 -1.5
vd22 d22 0 -0.05
m23 d23 g23 0 0 o_k1p w=1u l=1u
vg23 g23 0 -0.1
vd23 d23 0 -1.5
m24 d24 g24 0 b24 o_k1p w=1u l=1u
vg24 g24 0 -1.5
vd24 d24 0 -1.5
vb24 b24 0 1
m25 d25 g25 0 b25 o_k1p w=1u l=1u
vg25 g25 0 -3
vd25 d25 0 -0.05
vb25 b25 0 -0.5
m26 d26 g26 0 0 c_k1p w=1u l=1u
vg26 g26 0 -1.5
vd26 d26 0 -1.5
m27 d27 g27 0 0 c_k1p w=1u l=1u
vg27 g27 0 -1.5
vd27 d27 0 -0.05
m28 d28 g28 0 0 c_k1p w=1u l=1u
vg28 g28 0 -0.1
vd28 d28 0 -1.5
m29 d29 g29 0 b29 c_k1p w=1u l=1u
vg29 g29 0 -1.5
vd29 d29 0 -1.5
vb29 b29 0 1
m30 d30 g30 0 b30 c_k1p w=1u l=1u
vg30 g30 0 -3
vd30 d30 0 -0.05
vb30 b30 0 -0.5
m31 d31 g31 0 0 o_k1m w=1u l=1u
vg31 g31 0 1.5
vd31 d31 0 1.5
m32 d32 g32 0 0 o_k1m w=1u l=1u
vg32 g32 0 1.5
vd32 d32 0 0.05
m33 d33 g33 0 0 o_k1m w=1u l=1u
vg33 g33 0 0.1
vd33 d33 0 1.5
m34 d34 g34 0 b34 o_k1m w=1u l=1u
vg34 g34 0 1.5
vd34 d34 0 1.5
vb34 b34 0 -1
m35 d35 g35 0 b35 o_k1m w=1u l=1u
vg35 g35 0 3
vd35 d35 0 0.05
vb35 b35 0 0.5
m36 d36 g36 0 0 c_k1m w=1u l=1u
vg36 g36 0 1.5
vd36 d36 0 1.5
m37 d37 g37 0 0 c_k1m w=1u l=1u
vg37 g37 0 1.5
vd37 d37 0 0.05
m38 d38 g38 0 0 c_k1m w=1u l=1u
vg38 g38 0 0.1
vd38 d38 0 1.5
m39 d39 g39 0 b39 c_k1m w=1u l=1u
vg39 g39 0 1.5
vd39 d39 0 1.5
vb39 b39 0 -1
m40 d40 g40 0 b40 c_k1m w=1u l=1u
vg40 g40 0 3
vd40 d40 0 0.05
vb40 b40 0 0.5
m41 d41 g41 0 0 o_k146 w=1u l=1u
vg41 g41 0 1.5
vd41 d41 0 1.5
m42 d42 g42 0 0 o_k146 w=1u l=1u
vg42 g42 0 1.5
vd42 d42 0 0.05
m43 d43 g43 0 0 o_k146 w=1u l=1u
vg43 g43 0 0.1
vd43 d43 0 1.5
m44 d44 g44 0 b44 o_k146 w=1u l=1u
vg44 g44 0 1.5
vd44 d44 0 1.5
vb44 b44 0 -1
m45 d45 g45 0 b45 o_k146 w=1u l=1u
vg45 g45 0 3
vd45 d45 0 0.05
vb45 b45 0 0.5
m46 d46 g46 0 0 c_k146 w=1u l=1u
vg46 g46 0 1.5
vd46 d46 0 1.5
m47 d47 g47 0 0 c_k146 w=1u l=1u
vg47 g47 0 1.5
vd47 d47 0 0.05
m48 d48 g48 0 0 c_k146 w=1u l=1u
vg48 g48 0 0.1
vd48 d48 0 1.5
m49 d49 g49 0 b49 c_k146 w=1u l=1u
vg49 g49 0 1.5
vd49 d49 0 1.5
vb49 b49 0 -1
m50 d50 g50 0 b50 c_k146 w=1u l=1u
vg50 g50 0 3
vd50 d50 0 0.05
vb50 b50 0 0.5
m51 d51 g51 0 0 o_k1g w=0.5u l=0.15u nf=2 m=3
vg51 g51 0 1.5
vd51 d51 0 1.5
m52 d52 g52 0 0 o_k1g w=0.5u l=0.15u nf=2 m=3
vg52 g52 0 1.5
vd52 d52 0 0.05
m53 d53 g53 0 0 o_k1g w=0.5u l=0.15u nf=2 m=3
vg53 g53 0 0.1
vd53 d53 0 1.5
m54 d54 g54 0 b54 o_k1g w=0.5u l=0.15u nf=2 m=3
vg54 g54 0 1.5
vd54 d54 0 1.5
vb54 b54 0 -1
m55 d55 g55 0 b55 o_k1g w=0.5u l=0.15u nf=2 m=3
vg55 g55 0 3
vd55 d55 0 0.05
vb55 b55 0 0.5
m56 d56 g56 0 0 c_k1g w=0.5u l=0.15u nf=2 m=3
vg56 g56 0 1.5
vd56 d56 0 1.5
m57 d57 g57 0 0 c_k1g w=0.5u l=0.15u nf=2 m=3
vg57 g57 0 1.5
vd57 d57 0 0.05
m58 d58 g58 0 0 c_k1g w=0.5u l=0.15u nf=2 m=3
vg58 g58 0 0.1
vd58 d58 0 1.5
m59 d59 g59 0 b59 c_k1g w=0.5u l=0.15u nf=2 m=3
vg59 g59 0 1.5
vd59 d59 0 1.5
vb59 b59 0 -1
m60 d60 g60 0 b60 c_k1g w=0.5u l=0.15u nf=2 m=3
vg60 g60 0 3
vd60 d60 0 0.05
vb60 b60 0 0.5
m61 d61 g61 0 0 o_k1d w=1u l=1u delvto=0.05
vg61 g61 0 1.5
vd61 d61 0 1.5
m62 d62 g62 0 0 o_k1d w=1u l=1u delvto=0.05
vg62 g62 0 1.5
vd62 d62 0 0.05
m63 d63 g63 0 0 o_k1d w=1u l=1u delvto=0.05
vg63 g63 0 0.1
vd63 d63 0 1.5
m64 d64 g64 0 b64 o_k1d w=1u l=1u delvto=0.05
vg64 g64 0 1.5
vd64 d64 0 1.5
vb64 b64 0 -1
m65 d65 g65 0 b65 o_k1d w=1u l=1u delvto=0.05
vg65 g65 0 3
vd65 d65 0 0.05
vb65 b65 0 0.5
m66 d66 g66 0 0 c_k1d w=1u l=1u delvto=0.05
vg66 g66 0 1.5
vd66 d66 0 1.5
m67 d67 g67 0 0 c_k1d w=1u l=1u delvto=0.05
vg67 g67 0 1.5
vd67 d67 0 0.05
m68 d68 g68 0 0 c_k1d w=1u l=1u delvto=0.05
vg68 g68 0 0.1
vd68 d68 0 1.5
m69 d69 g69 0 b69 c_k1d w=1u l=1u delvto=0.05
vg69 g69 0 1.5
vd69 d69 0 1.5
vb69 b69 0 -1
m70 d70 g70 0 b70 c_k1d w=1u l=1u delvto=0.05
vg70 g70 0 3
vd70 d70 0 0.05
vb70 b70 0 0.5
m71 d71 g71 0 0 o_k1v w=1u l=1u
vg71 g71 0 1.5
vd71 d71 0 1.5
m72 d72 g72 0 0 o_k1v w=1u l=1u
vg72 g72 0 1.5
vd72 d72 0 0.05
m73 d73 g73 0 0 o_k1v w=1u l=1u
vg73 g73 0 0.1
vd73 d73 0 1.5
m74 d74 g74 0 b74 o_k1v w=1u l=1u
vg74 g74 0 1.5
vd74 d74 0 1.5
vb74 b74 0 -1
m75 d75 g75 0 b75 o_k1v w=1u l=1u
vg75 g75 0 3
vd75 d75 0 0.05
vb75 b75 0 0.5
m76 d76 g76 0 0 c_k1v w=1u l=1u
vg76 g76 0 1.5
vd76 d76 0 1.5
m77 d77 g77 0 0 c_k1v w=1u l=1u
vg77 g77 0 1.5
vd77 d77 0 0.05
m78 d78 g78 0 0 c_k1v w=1u l=1u
vg78 g78 0 0.1
vd78 d78 0 1.5
m79 d79 g79 0 b79 c_k1v w=1u l=1u
vg79 g79 0 1.5
vd79 d79 0 1.5
vb79 b79 0 -1
m80 d80 g80 0 b80 c_k1v w=1u l=1u
vg80 g80 0 3
vd80 d80 0 0.05
vb80 b80 0 0.5
m81 d81 g81 0 0 o_k1f w=1u l=1u
vg81 g81 0 1.5
vd81 d81 0 1.5
m82 d82 g82 0 0 o_k1f w=1u l=1u
vg82 g82 0 1.5
vd82 d82 0 0.05
m83 d83 g83 0 0 o_k1f w=1u l=1u
vg83 g83 0 0.1
vd83 d83 0 1.5
m84 d84 g84 0 b84 o_k1f w=1u l=1u
vg84 g84 0 1.5
vd84 d84 0 1.5
vb84 b84 0 -1
m85 d85 g85 0 b85 o_k1f w=1u l=1u
vg85 g85 0 3
vd85 d85 0 0.05
vb85 b85 0 0.5
m86 d86 g86 0 0 c_k1f w=1u l=1u
vg86 g86 0 1.5
vd86 d86 0 1.5
m87 d87 g87 0 0 c_k1f w=1u l=1u
vg87 g87 0 1.5
vd87 d87 0 0.05
m88 d88 g88 0 0 c_k1f w=1u l=1u
vg88 g88 0 0.1
vd88 d88 0 1.5
m89 d89 g89 0 b89 c_k1f w=1u l=1u
vg89 g89 0 1.5
vd89 d89 0 1.5
vb89 b89 0 -1
m90 d90 g90 0 b90 c_k1f w=1u l=1u
vg90 g90 0 3
vd90 d90 0 0.05
vb90 b90 0 0.5
m91 d91 g91 0 0 o_k1w w=1u l=1u
vg91 g91 0 1.5
vd91 d91 0 1.5
m92 d92 g92 0 0 o_k1w w=1u l=1u
vg92 g92 0 1.5
vd92 d92 0 0.05
m93 d93 g93 0 0 o_k1w w=1u l=1u
vg93 g93 0 0.1
vd93 d93 0 1.5
m94 d94 g94 0 b94 o_k1w w=1u l=1u
vg94 g94 0 1.5
vd94 d94 0 1.5
vb94 b94 0 -1
m95 d95 g95 0 b95 o_k1w w=1u l=1u
vg95 g95 0 3
vd95 d95 0 0.05
vb95 b95 0 0.5
m96 d96 g96 0 0 c_k1w w=1u l=1u
vg96 g96 0 1.5
vd96 d96 0 1.5
m97 d97 g97 0 0 c_k1w w=1u l=1u
vg97 g97 0 1.5
vd97 d97 0 0.05
m98 d98 g98 0 0 c_k1w w=1u l=1u
vg98 g98 0 0.1
vd98 d98 0 1.5
m99 d99 g99 0 b99 c_k1w w=1u l=1u
vg99 g99 0 1.5
vd99 d99 0 1.5
vb99 b99 0 -1
m100 d100 g100 0 b100 c_k1w w=1u l=1u
vg100 g100 0 3
vd100 d100 0 0.05
vb100 b100 0 0.5
m101 d101 g101 0 0 o_k2 w=1u l=1u
vg101 g101 0 1.5
vd101 d101 0 1.5
m102 d102 g102 0 0 o_k2 w=1u l=1u
vg102 g102 0 1.5
vd102 d102 0 0.05
m103 d103 g103 0 0 o_k2 w=1u l=1u
vg103 g103 0 0.1
vd103 d103 0 1.5
m104 d104 g104 0 b104 o_k2 w=1u l=1u
vg104 g104 0 1.5
vd104 d104 0 1.5
vb104 b104 0 -1
m105 d105 g105 0 b105 o_k2 w=1u l=1u
vg105 g105 0 3
vd105 d105 0 0.05
vb105 b105 0 0.5
m106 d106 g106 0 0 c_k2 w=1u l=1u
vg106 g106 0 1.5
vd106 d106 0 1.5
m107 d107 g107 0 0 c_k2 w=1u l=1u
vg107 g107 0 1.5
vd107 d107 0 0.05
m108 d108 g108 0 0 c_k2 w=1u l=1u
vg108 g108 0 0.1
vd108 d108 0 1.5
m109 d109 g109 0 b109 c_k2 w=1u l=1u
vg109 g109 0 1.5
vd109 d109 0 1.5
vb109 b109 0 -1
m110 d110 g110 0 b110 c_k2 w=1u l=1u
vg110 g110 0 3
vd110 d110 0 0.05
vb110 b110 0 0.5
m111 d111 g111 0 0 o_k2l w=1u l=1u
vg111 g111 0 1.5
vd111 d111 0 1.5
m112 d112 g112 0 0 o_k2l w=1u l=1u
vg112 g112 0 1.5
vd112 d112 0 0.05
m113 d113 g113 0 0 o_k2l w=1u l=1u
vg113 g113 0 0.1
vd113 d113 0 1.5
m114 d114 g114 0 b114 o_k2l w=1u l=1u
vg114 g114 0 1.5
vd114 d114 0 1.5
vb114 b114 0 -1
m115 d115 g115 0 b115 o_k2l w=1u l=1u
vg115 g115 0 3
vd115 d115 0 0.05
vb115 b115 0 0.5
m116 d116 g116 0 0 c_k2l w=1u l=1u
vg116 g116 0 1.5
vd116 d116 0 1.5
m117 d117 g117 0 0 c_k2l w=1u l=1u
vg117 g117 0 1.5
vd117 d117 0 0.05
m118 d118 g118 0 0 c_k2l w=1u l=1u
vg118 g118 0 0.1
vd118 d118 0 1.5
m119 d119 g119 0 b119 c_k2l w=1u l=1u
vg119 g119 0 1.5
vd119 d119 0 1.5
vb119 b119 0 -1
m120 d120 g120 0 b120 c_k2l w=1u l=1u
vg120 g120 0 3
vd120 d120 0 0.05
vb120 b120 0 0.5
m121 d121 g121 0 0 o_k2s w=1u l=1u
vg121 g121 0 1.5
vd121 d121 0 1.5
m122 d122 g122 0 b122 o_k2s w=1u l=1u
vg122 g122 0 1.5
vd122 d122 0 1.5
vb122 b122 0 -5
m123 d123 g123 0 b123 o_k2s w=1u l=1u
vg123 g123 0 1.5
vd123 d123 0 1.5
vb123 b123 0 -20
m124 d124 g124 0 b124 o_k2s w=1u l=1u
vg124 g124 0 1.5
vd124 d124 0 1.5
vb124 b124 0 -60
m125 d125 g125 0 b125 o_k2s w=1u l=1u
vg125 g125 0 0.1
vd125 d125 0 0.05
vb125 b125 0 -5
m126 d126 g126 0 0 c_k2s w=1u l=1u
vg126 g126 0 1.5
vd126 d126 0 1.5
m127 d127 g127 0 b127 c_k2s w=1u l=1u
vg127 g127 0 1.5
vd127 d127 0 1.5
vb127 b127 0 -5
m128 d128 g128 0 b128 c_k2s w=1u l=1u
vg128 g128 0 1.5
vd128 d128 0 1.5
vb128 b128 0 -20
m129 d129 g129 0 b129 c_k2s w=1u l=1u
vg129 g129 0 1.5
vd129 d129 0 1.5
vb129 b129 0 -60
m130 d130 g130 0 b130 c_k2s w=1u l=1u
vg130 g130 0 0.1
vd130 d130 0 0.05
vb130 b130 0 -5
m131 d131 g131 0 0 o_k2p w=1u l=1u
vg131 g131 0 -1.5
vd131 d131 0 -1.5
m132 d132 g132 0 0 o_k2p w=1u l=1u
vg132 g132 0 -1.5
vd132 d132 0 -0.05
m133 d133 g133 0 0 o_k2p w=1u l=1u
vg133 g133 0 -0.1
vd133 d133 0 -1.5
m134 d134 g134 0 b134 o_k2p w=1u l=1u
vg134 g134 0 -1.5
vd134 d134 0 -1.5
vb134 b134 0 1
m135 d135 g135 0 b135 o_k2p w=1u l=1u
vg135 g135 0 -3
vd135 d135 0 -0.05
vb135 b135 0 -0.5
m136 d136 g136 0 0 c_k2p w=1u l=1u
vg136 g136 0 -1.5
vd136 d136 0 -1.5
m137 d137 g137 0 0 c_k2p w=1u l=1u
vg137 g137 0 -1.5
vd137 d137 0 -0.05
m138 d138 g138 0 0 c_k2p w=1u l=1u
vg138 g138 0 -0.1
vd138 d138 0 -1.5
m139 d139 g139 0 b139 c_k2p w=1u l=1u
vg139 g139 0 -1.5
vd139 d139 0 -1.5
vb139 b139 0 1
m140 d140 g140 0 b140 c_k2p w=1u l=1u
vg140 g140 0 -3
vd140 d140 0 -0.05
vb140 b140 0 -0.5
m141 d141 g141 0 0 o_k2m w=1u l=1u
vg141 g141 0 1.5
vd141 d141 0 1.5
m142 d142 g142 0 0 o_k2m w=1u l=1u
vg142 g142 0 1.5
vd142 d142 0 0.05
m143 d143 g143 0 0 o_k2m w=1u l=1u
vg143 g143 0 0.1
vd143 d143 0 1.5
m144 d144 g144 0 b144 o_k2m w=1u l=1u
vg144 g144 0 1.5
vd144 d144 0 1.5
vb144 b144 0 -1
m145 d145 g145 0 b145 o_k2m w=1u l=1u
vg145 g145 0 3
vd145 d145 0 0.05
vb145 b145 0 0.5
m146 d146 g146 0 0 c_k2m w=1u l=1u
vg146 g146 0 1.5
vd146 d146 0 1.5
m147 d147 g147 0 0 c_k2m w=1u l=1u
vg147 g147 0 1.5
vd147 d147 0 0.05
m148 d148 g148 0 0 c_k2m w=1u l=1u
vg148 g148 0 0.1
vd148 d148 0 1.5
m149 d149 g149 0 b149 c_k2m w=1u l=1u
vg149 g149 0 1.5
vd149 d149 0 1.5
vb149 b149 0 -1
m150 d150 g150 0 b150 c_k2m w=1u l=1u
vg150 g150 0 3
vd150 d150 0 0.05
vb150 b150 0 0.5
m151 d151 g151 0 0 o_k2g w=0.5u l=0.15u nf=2 m=3
vg151 g151 0 1.5
vd151 d151 0 1.5
m152 d152 g152 0 0 o_k2g w=0.5u l=0.15u nf=2 m=3
vg152 g152 0 1.5
vd152 d152 0 0.05
m153 d153 g153 0 0 o_k2g w=0.5u l=0.15u nf=2 m=3
vg153 g153 0 0.1
vd153 d153 0 1.5
m154 d154 g154 0 b154 o_k2g w=0.5u l=0.15u nf=2 m=3
vg154 g154 0 1.5
vd154 d154 0 1.5
vb154 b154 0 -1
m155 d155 g155 0 b155 o_k2g w=0.5u l=0.15u nf=2 m=3
vg155 g155 0 3
vd155 d155 0 0.05
vb155 b155 0 0.5
m156 d156 g156 0 0 c_k2g w=0.5u l=0.15u nf=2 m=3
vg156 g156 0 1.5
vd156 d156 0 1.5
m157 d157 g157 0 0 c_k2g w=0.5u l=0.15u nf=2 m=3
vg157 g157 0 1.5
vd157 d157 0 0.05
m158 d158 g158 0 0 c_k2g w=0.5u l=0.15u nf=2 m=3
vg158 g158 0 0.1
vd158 d158 0 1.5
m159 d159 g159 0 b159 c_k2g w=0.5u l=0.15u nf=2 m=3
vg159 g159 0 1.5
vd159 d159 0 1.5
vb159 b159 0 -1
m160 d160 g160 0 b160 c_k2g w=0.5u l=0.15u nf=2 m=3
vg160 g160 0 3
vd160 d160 0 0.05
vb160 b160 0 0.5
m161 d161 g161 0 0 o_k2v w=1u l=1u
vg161 g161 0 1.5
vd161 d161 0 1.5
m162 d162 g162 0 0 o_k2v w=1u l=1u
vg162 g162 0 1.5
vd162 d162 0 0.05
m163 d163 g163 0 0 o_k2v w=1u l=1u
vg163 g163 0 0.1
vd163 d163 0 1.5
m164 d164 g164 0 b164 o_k2v w=1u l=1u
vg164 g164 0 1.5
vd164 d164 0 1.5
vb164 b164 0 -1
m165 d165 g165 0 b165 o_k2v w=1u l=1u
vg165 g165 0 3
vd165 d165 0 0.05
vb165 b165 0 0.5
m166 d166 g166 0 0 c_k2v w=1u l=1u
vg166 g166 0 1.5
vd166 d166 0 1.5
m167 d167 g167 0 0 c_k2v w=1u l=1u
vg167 g167 0 1.5
vd167 d167 0 0.05
m168 d168 g168 0 0 c_k2v w=1u l=1u
vg168 g168 0 0.1
vd168 d168 0 1.5
m169 d169 g169 0 b169 c_k2v w=1u l=1u
vg169 g169 0 1.5
vd169 d169 0 1.5
vb169 b169 0 -1
m170 d170 g170 0 b170 c_k2v w=1u l=1u
vg170 g170 0 3
vd170 d170 0 0.05
vb170 b170 0 0.5
m171 d171 g171 0 0 o_v w=1u l=1u
vg171 g171 0 1.5
vd171 d171 0 1.5
m172 d172 g172 0 0 o_v w=1u l=1u
vg172 g172 0 1.5
vd172 d172 0 0.05
m173 d173 g173 0 0 o_v w=1u l=1u
vg173 g173 0 0.1
vd173 d173 0 1.5
m174 d174 g174 0 b174 o_v w=1u l=1u
vg174 g174 0 1.5
vd174 d174 0 1.5
vb174 b174 0 -1
m175 d175 g175 0 b175 o_v w=1u l=1u
vg175 g175 0 3
vd175 d175 0 0.05
vb175 b175 0 0.5
m176 d176 g176 0 0 c_v w=1u l=1u
vg176 g176 0 1.5
vd176 d176 0 1.5
m177 d177 g177 0 0 c_v w=1u l=1u
vg177 g177 0 1.5
vd177 d177 0 0.05
m178 d178 g178 0 0 c_v w=1u l=1u
vg178 g178 0 0.1
vd178 d178 0 1.5
m179 d179 g179 0 b179 c_v w=1u l=1u
vg179 g179 0 1.5
vd179 d179 0 1.5
vb179 b179 0 -1
m180 d180 g180 0 b180 c_v w=1u l=1u
vg180 g180 0 3
vd180 d180 0 0.05
vb180 b180 0 0.5
m181 d181 g181 0 0 o_vf w=1u l=1u
vg181 g181 0 1.5
vd181 d181 0 1.5
m182 d182 g182 0 0 o_vf w=1u l=1u
vg182 g182 0 1.5
vd182 d182 0 0.05
m183 d183 g183 0 0 o_vf w=1u l=1u
vg183 g183 0 0.1
vd183 d183 0 1.5
m184 d184 g184 0 b184 o_vf w=1u l=1u
vg184 g184 0 1.5
vd184 d184 0 1.5
vb184 b184 0 -1
m185 d185 g185 0 b185 o_vf w=1u l=1u
vg185 g185 0 3
vd185 d185 0 0.05
vb185 b185 0 0.5
m186 d186 g186 0 0 c_vf w=1u l=1u
vg186 g186 0 1.5
vd186 d186 0 1.5
m187 d187 g187 0 0 c_vf w=1u l=1u
vg187 g187 0 1.5
vd187 d187 0 0.05
m188 d188 g188 0 0 c_vf w=1u l=1u
vg188 g188 0 0.1
vd188 d188 0 1.5
m189 d189 g189 0 b189 c_vf w=1u l=1u
vg189 g189 0 1.5
vd189 d189 0 1.5
vb189 b189 0 -1
m190 d190 g190 0 b190 c_vf w=1u l=1u
vg190 g190 0 3
vd190 d190 0 0.05
vb190 b190 0 0.5
m191 d191 g191 0 0 o_v46 w=1u l=1u
vg191 g191 0 1.5
vd191 d191 0 1.5
m192 d192 g192 0 0 o_v46 w=1u l=1u
vg192 g192 0 1.5
vd192 d192 0 0.05
m193 d193 g193 0 0 o_v46 w=1u l=1u
vg193 g193 0 0.1
vd193 d193 0 1.5
m194 d194 g194 0 b194 o_v46 w=1u l=1u
vg194 g194 0 1.5
vd194 d194 0 1.5
vb194 b194 0 -1
m195 d195 g195 0 b195 o_v46 w=1u l=1u
vg195 g195 0 3
vd195 d195 0 0.05
vb195 b195 0 0.5
m196 d196 g196 0 0 c_v46 w=1u l=1u
vg196 g196 0 1.5
vd196 d196 0 1.5
m197 d197 g197 0 0 c_v46 w=1u l=1u
vg197 g197 0 1.5
vd197 d197 0 0.05
m198 d198 g198 0 0 c_v46 w=1u l=1u
vg198 g198 0 0.1
vd198 d198 0 1.5
m199 d199 g199 0 b199 c_v46 w=1u l=1u
vg199 g199 0 1.5
vd199 d199 0 1.5
vb199 b199 0 -1
m200 d200 g200 0 b200 c_v46 w=1u l=1u
vg200 g200 0 3
vd200 d200 0 0.05
vb200 b200 0 0.5
m201 d201 g201 0 0 o_vp w=1u l=1u
vg201 g201 0 -1.5
vd201 d201 0 -1.5
m202 d202 g202 0 0 o_vp w=1u l=1u
vg202 g202 0 -1.5
vd202 d202 0 -0.05
m203 d203 g203 0 0 o_vp w=1u l=1u
vg203 g203 0 -0.1
vd203 d203 0 -1.5
m204 d204 g204 0 b204 o_vp w=1u l=1u
vg204 g204 0 -1.5
vd204 d204 0 -1.5
vb204 b204 0 1
m205 d205 g205 0 b205 o_vp w=1u l=1u
vg205 g205 0 -3
vd205 d205 0 -0.05
vb205 b205 0 -0.5
m206 d206 g206 0 0 c_vp w=1u l=1u
vg206 g206 0 -1.5
vd206 d206 0 -1.5
m207 d207 g207 0 0 c_vp w=1u l=1u
vg207 g207 0 -1.5
vd207 d207 0 -0.05
m208 d208 g208 0 0 c_vp w=1u l=1u
vg208 g208 0 -0.1
vd208 d208 0 -1.5
m209 d209 g209 0 b209 c_vp w=1u l=1u
vg209 g209 0 -1.5
vd209 d209 0 -1.5
vb209 b209 0 1
m210 d210 g210 0 b210 c_vp w=1u l=1u
vg210 g210 0 -3
vd210 d210 0 -0.05
vb210 b210 0 -0.5
m211 d211 g211 0 0 o_vn w=1u l=1u
vg211 g211 0 1.5
vd211 d211 0 1.5
m212 d212 g212 0 0 o_vn w=1u l=1u
vg212 g212 0 1.5
vd212 d212 0 0.05
m213 d213 g213 0 0 o_vn w=1u l=1u
vg213 g213 0 0.1
vd213 d213 0 1.5
m214 d214 g214 0 b214 o_vn w=1u l=1u
vg214 g214 0 1.5
vd214 d214 0 1.5
vb214 b214 0 -1
m215 d215 g215 0 b215 o_vn w=1u l=1u
vg215 g215 0 3
vd215 d215 0 0.05
vb215 b215 0 0.5
m216 d216 g216 0 0 c_vn w=1u l=1u
vg216 g216 0 1.5
vd216 d216 0 1.5
m217 d217 g217 0 0 c_vn w=1u l=1u
vg217 g217 0 1.5
vd217 d217 0 0.05
m218 d218 g218 0 0 c_vn w=1u l=1u
vg218 g218 0 0.1
vd218 d218 0 1.5
m219 d219 g219 0 b219 c_vn w=1u l=1u
vg219 g219 0 1.5
vd219 d219 0 1.5
vb219 b219 0 -1
m220 d220 g220 0 b220 c_vn w=1u l=1u
vg220 g220 0 3
vd220 d220 0 0.05
vb220 b220 0 0.5
m221 d221 g221 0 0 o_vt w=1u l=1u
vg221 g221 0 1.5
vd221 d221 0 1.5
m222 d222 g222 0 0 o_vt w=1u l=1u
vg222 g222 0 1.5
vd222 d222 0 0.05
m223 d223 g223 0 0 o_vt w=1u l=1u
vg223 g223 0 0.1
vd223 d223 0 1.5
m224 d224 g224 0 b224 o_vt w=1u l=1u
vg224 g224 0 1.5
vd224 d224 0 1.5
vb224 b224 0 -1
m225 d225 g225 0 b225 o_vt w=1u l=1u
vg225 g225 0 3
vd225 d225 0 0.05
vb225 b225 0 0.5
m226 d226 g226 0 0 c_vt w=1u l=1u
vg226 g226 0 1.5
vd226 d226 0 1.5
m227 d227 g227 0 0 c_vt w=1u l=1u
vg227 g227 0 1.5
vd227 d227 0 0.05
m228 d228 g228 0 0 c_vt w=1u l=1u
vg228 g228 0 0.1
vd228 d228 0 1.5
m229 d229 g229 0 b229 c_vt w=1u l=1u
vg229 g229 0 1.5
vd229 d229 0 1.5
vb229 b229 0 -1
m230 d230 g230 0 b230 c_vt w=1u l=1u
vg230 g230 0 3
vd230 d230 0 0.05
vb230 b230 0 0.5
m231 d231 g231 0 0 o_vl w=1u l=1u
vg231 g231 0 1.5
vd231 d231 0 1.5
m232 d232 g232 0 0 o_vl w=1u l=1u
vg232 g232 0 1.5
vd232 d232 0 0.05
m233 d233 g233 0 0 o_vl w=1u l=1u
vg233 g233 0 0.1
vd233 d233 0 1.5
m234 d234 g234 0 b234 o_vl w=1u l=1u
vg234 g234 0 1.5
vd234 d234 0 1.5
vb234 b234 0 -1
m235 d235 g235 0 b235 o_vl w=1u l=1u
vg235 g235 0 3
vd235 d235 0 0.05
vb235 b235 0 0.5
m236 d236 g236 0 0 c_vl w=1u l=1u
vg236 g236 0 1.5
vd236 d236 0 1.5
m237 d237 g237 0 0 c_vl w=1u l=1u
vg237 g237 0 1.5
vd237 d237 0 0.05
m238 d238 g238 0 0 c_vl w=1u l=1u
vg238 g238 0 0.1
vd238 d238 0 1.5
m239 d239 g239 0 b239 c_vl w=1u l=1u
vg239 g239 0 1.5
vd239 d239 0 1.5
vb239 b239 0 -1
m240 d240 g240 0 b240 c_vl w=1u l=1u
vg240 g240 0 3
vd240 d240 0 0.05
vb240 b240 0 0.5
m241 d241 g241 0 0 o_vlv w=1u l=1u
vg241 g241 0 1.5
vd241 d241 0 1.5
m242 d242 g242 0 0 o_vlv w=1u l=1u
vg242 g242 0 1.5
vd242 d242 0 0.05
m243 d243 g243 0 0 o_vlv w=1u l=1u
vg243 g243 0 0.1
vd243 d243 0 1.5
m244 d244 g244 0 b244 o_vlv w=1u l=1u
vg244 g244 0 1.5
vd244 d244 0 1.5
vb244 b244 0 -1
m245 d245 g245 0 b245 o_vlv w=1u l=1u
vg245 g245 0 3
vd245 d245 0 0.05
vb245 b245 0 0.5
m246 d246 g246 0 0 c_vlv w=1u l=1u
vg246 g246 0 1.5
vd246 d246 0 1.5
m247 d247 g247 0 0 c_vlv w=1u l=1u
vg247 g247 0 1.5
vd247 d247 0 0.05
m248 d248 g248 0 0 c_vlv w=1u l=1u
vg248 g248 0 0.1
vd248 d248 0 1.5
m249 d249 g249 0 b249 c_vlv w=1u l=1u
vg249 g249 0 1.5
vd249 d249 0 1.5
vb249 b249 0 -1
m250 d250 g250 0 b250 c_vlv w=1u l=1u
vg250 g250 0 3
vd250 d250 0 0.05
vb250 b250 0 0.5
m251 d251 g251 0 0 o_vd w=1u l=1u delvto=-0.05
vg251 g251 0 1.5
vd251 d251 0 1.5
m252 d252 g252 0 0 o_vd w=1u l=1u delvto=-0.05
vg252 g252 0 1.5
vd252 d252 0 0.05
m253 d253 g253 0 0 o_vd w=1u l=1u delvto=-0.05
vg253 g253 0 0.1
vd253 d253 0 1.5
m254 d254 g254 0 b254 o_vd w=1u l=1u delvto=-0.05
vg254 g254 0 1.5
vd254 d254 0 1.5
vb254 b254 0 -1
m255 d255 g255 0 b255 o_vd w=1u l=1u delvto=-0.05
vg255 g255 0 3
vd255 d255 0 0.05
vb255 b255 0 0.5
m256 d256 g256 0 0 c_vd w=1u l=1u delvto=-0.05
vg256 g256 0 1.5
vd256 d256 0 1.5
m257 d257 g257 0 0 c_vd w=1u l=1u delvto=-0.05
vg257 g257 0 1.5
vd257 d257 0 0.05
m258 d258 g258 0 0 c_vd w=1u l=1u delvto=-0.05
vg258 g258 0 0.1
vd258 d258 0 1.5
m259 d259 g259 0 b259 c_vd w=1u l=1u delvto=-0.05
vg259 g259 0 1.5
vd259 d259 0 1.5
vb259 b259 0 -1
m260 d260 g260 0 b260 c_vd w=1u l=1u delvto=-0.05
vg260 g260 0 3
vd260 d260 0 0.05
vb260 b260 0 0.5
m261 d261 g261 0 0 o_vm w=1u l=1u
vg261 g261 0 1.5
vd261 d261 0 1.5
m262 d262 g262 0 0 o_vm w=1u l=1u
vg262 g262 0 1.5
vd262 d262 0 0.05
m263 d263 g263 0 b263 o_vm w=1u l=1u
vg263 g263 0 1.5
vd263 d263 0 1.5
vb263 b263 0 -1
m264 d264 g264 0 b264 o_vm w=1u l=1u
vg264 g264 0 3
vd264 d264 0 0.05
vb264 b264 0 0.5
m265 d265 g265 0 0 o_vm w=1u l=1u
vg265 g265 0 3
vd265 d265 0 1.5
m266 d266 g266 0 0 c_vm w=1u l=1u
vg266 g266 0 1.5
vd266 d266 0 1.5
m267 d267 g267 0 0 c_vm w=1u l=1u
vg267 g267 0 1.5
vd267 d267 0 0.05
m268 d268 g268 0 b268 c_vm w=1u l=1u
vg268 g268 0 1.5
vd268 d268 0 1.5
vb268 b268 0 -1
m269 d269 g269 0 b269 c_vm w=1u l=1u
vg269 g269 0 3
vd269 d269 0 0.05
vb269 b269 0 0.5
m270 d270 g270 0 0 c_vm w=1u l=1u
vg270 g270 0 3
vd270 d270 0 1.5
m271 d271 g271 0 0 o_vg w=0.5u l=0.15u nf=2 m=3
vg271 g271 0 1.5
vd271 d271 0 1.5
m272 d272 g272 0 0 o_vg w=0.5u l=0.15u nf=2 m=3
vg272 g272 0 1.5
vd272 d272 0 0.05
m273 d273 g273 0 0 o_vg w=0.5u l=0.15u nf=2 m=3
vg273 g273 0 0.1
vd273 d273 0 1.5
m274 d274 g274 0 b274 o_vg w=0.5u l=0.15u nf=2 m=3
vg274 g274 0 1.5
vd274 d274 0 1.5
vb274 b274 0 -1
m275 d275 g275 0 b275 o_vg w=0.5u l=0.15u nf=2 m=3
vg275 g275 0 3
vd275 d275 0 0.05
vb275 b275 0 0.5
m276 d276 g276 0 0 c_vg w=0.5u l=0.15u nf=2 m=3
vg276 g276 0 1.5
vd276 d276 0 1.5
m277 d277 g277 0 0 c_vg w=0.5u l=0.15u nf=2 m=3
vg277 g277 0 1.5
vd277 d277 0 0.05
m278 d278 g278 0 0 c_vg w=0.5u l=0.15u nf=2 m=3
vg278 g278 0 0.1
vd278 d278 0 1.5
m279 d279 g279 0 b279 c_vg w=0.5u l=0.15u nf=2 m=3
vg279 g279 0 1.5
vd279 d279 0 1.5
vb279 b279 0 -1
m280 d280 g280 0 b280 c_vg w=0.5u l=0.15u nf=2 m=3
vg280 g280 0 3
vd280 d280 0 0.05
vb280 b280 0 0.5
m281 d281 g281 0 0 o_b w=1u l=1u
vg281 g281 0 1.5
vd281 d281 0 1.5
m282 d282 g282 0 b282 o_b w=1u l=1u
vg282 g282 0 1.5
vd282 d282 0 1.5
vb282 b282 0 -5
m283 d283 g283 0 b283 o_b w=1u l=1u
vg283 g283 0 1.5
vd283 d283 0 1.5
vb283 b283 0 -20
m284 d284 g284 0 b284 o_b w=1u l=1u
vg284 g284 0 1.5
vd284 d284 0 1.5
vb284 b284 0 -60
m285 d285 g285 0 b285 o_b w=1u l=1u
vg285 g285 0 0.1
vd285 d285 0 0.05
vb285 b285 0 -5
m286 d286 g286 0 0 c_b w=1u l=1u
vg286 g286 0 1.5
vd286 d286 0 1.5
m287 d287 g287 0 b287 c_b w=1u l=1u
vg287 g287 0 1.5
vd287 d287 0 1.5
vb287 b287 0 -5
m288 d288 g288 0 b288 c_b w=1u l=1u
vg288 g288 0 1.5
vd288 d288 0 1.5
vb288 b288 0 -20
m289 d289 g289 0 b289 c_b w=1u l=1u
vg289 g289 0 1.5
vd289 d289 0 1.5
vb289 b289 0 -60
m290 d290 g290 0 b290 c_b w=1u l=1u
vg290 g290 0 0.1
vd290 d290 0 0.05
vb290 b290 0 -5
m291 d291 g291 0 0 o_b10 w=1u l=1u
vg291 g291 0 1.5
vd291 d291 0 1.5
m292 d292 g292 0 b292 o_b10 w=1u l=1u
vg292 g292 0 1.5
vd292 d292 0 1.5
vb292 b292 0 -5
m293 d293 g293 0 b293 o_b10 w=1u l=1u
vg293 g293 0 1.5
vd293 d293 0 1.5
vb293 b293 0 -20
m294 d294 g294 0 b294 o_b10 w=1u l=1u
vg294 g294 0 1.5
vd294 d294 0 1.5
vb294 b294 0 -60
m295 d295 g295 0 b295 o_b10 w=1u l=1u
vg295 g295 0 0.1
vd295 d295 0 0.05
vb295 b295 0 -5
m296 d296 g296 0 0 c_b10 w=1u l=1u
vg296 g296 0 1.5
vd296 d296 0 1.5
m297 d297 g297 0 b297 c_b10 w=1u l=1u
vg297 g297 0 1.5
vd297 d297 0 1.5
vb297 b297 0 -5
m298 d298 g298 0 b298 c_b10 w=1u l=1u
vg298 g298 0 1.5
vd298 d298 0 1.5
vb298 b298 0 -20
m299 d299 g299 0 b299 c_b10 w=1u l=1u
vg299 g299 0 1.5
vd299 d299 0 1.5
vb299 b299 0 -60
m300 d300 g300 0 b300 c_b10 w=1u l=1u
vg300 g300 0 0.1
vd300 d300 0 0.05
vb300 b300 0 -5
m301 d301 g301 0 0 o_b40 w=1u l=1u
vg301 g301 0 1.5
vd301 d301 0 1.5
m302 d302 g302 0 b302 o_b40 w=1u l=1u
vg302 g302 0 1.5
vd302 d302 0 1.5
vb302 b302 0 -5
m303 d303 g303 0 b303 o_b40 w=1u l=1u
vg303 g303 0 1.5
vd303 d303 0 1.5
vb303 b303 0 -20
m304 d304 g304 0 b304 o_b40 w=1u l=1u
vg304 g304 0 1.5
vd304 d304 0 1.5
vb304 b304 0 -60
m305 d305 g305 0 b305 o_b40 w=1u l=1u
vg305 g305 0 0.1
vd305 d305 0 0.05
vb305 b305 0 -5
m306 d306 g306 0 0 c_b40 w=1u l=1u
vg306 g306 0 1.5
vd306 d306 0 1.5
m307 d307 g307 0 b307 c_b40 w=1u l=1u
vg307 g307 0 1.5
vd307 d307 0 1.5
vb307 b307 0 -5
m308 d308 g308 0 b308 c_b40 w=1u l=1u
vg308 g308 0 1.5
vd308 d308 0 1.5
vb308 b308 0 -20
m309 d309 g309 0 b309 c_b40 w=1u l=1u
vg309 g309 0 1.5
vd309 d309 0 1.5
vb309 b309 0 -60
m310 d310 g310 0 b310 c_b40 w=1u l=1u
vg310 g310 0 0.1
vd310 d310 0 0.05
vb310 b310 0 -5
m311 d311 g311 0 0 o_b5 w=1u l=1u
vg311 g311 0 1.5
vd311 d311 0 1.5
m312 d312 g312 0 b312 o_b5 w=1u l=1u
vg312 g312 0 1.5
vd312 d312 0 1.5
vb312 b312 0 -5
m313 d313 g313 0 b313 o_b5 w=1u l=1u
vg313 g313 0 1.5
vd313 d313 0 1.5
vb313 b313 0 -20
m314 d314 g314 0 b314 o_b5 w=1u l=1u
vg314 g314 0 1.5
vd314 d314 0 1.5
vb314 b314 0 -60
m315 d315 g315 0 b315 o_b5 w=1u l=1u
vg315 g315 0 0.1
vd315 d315 0 0.05
vb315 b315 0 -5
m316 d316 g316 0 0 c_b5 w=1u l=1u
vg316 g316 0 1.5
vd316 d316 0 1.5
m317 d317 g317 0 b317 c_b5 w=1u l=1u
vg317 g317 0 1.5
vd317 d317 0 1.5
vb317 b317 0 -5
m318 d318 g318 0 b318 c_b5 w=1u l=1u
vg318 g318 0 1.5
vd318 d318 0 1.5
vb318 b318 0 -20
m319 d319 g319 0 b319 c_b5 w=1u l=1u
vg319 g319 0 1.5
vd319 d319 0 1.5
vb319 b319 0 -60
m320 d320 g320 0 b320 c_b5 w=1u l=1u
vg320 g320 0 0.1
vd320 d320 0 0.05
vb320 b320 0 -5
m321 d321 g321 0 0 o_bn w=1u l=1u
vg321 g321 0 1.5
vd321 d321 0 1.5
m322 d322 g322 0 b322 o_bn w=1u l=1u
vg322 g322 0 1.5
vd322 d322 0 1.5
vb322 b322 0 -5
m323 d323 g323 0 b323 o_bn w=1u l=1u
vg323 g323 0 1.5
vd323 d323 0 1.5
vb323 b323 0 -20
m324 d324 g324 0 b324 o_bn w=1u l=1u
vg324 g324 0 1.5
vd324 d324 0 1.5
vb324 b324 0 -60
m325 d325 g325 0 b325 o_bn w=1u l=1u
vg325 g325 0 0.1
vd325 d325 0 0.05
vb325 b325 0 -5
m326 d326 g326 0 0 c_bn w=1u l=1u
vg326 g326 0 1.5
vd326 d326 0 1.5
m327 d327 g327 0 b327 c_bn w=1u l=1u
vg327 g327 0 1.5
vd327 d327 0 1.5
vb327 b327 0 -5
m328 d328 g328 0 b328 c_bn w=1u l=1u
vg328 g328 0 1.5
vd328 d328 0 1.5
vb328 b328 0 -20
m329 d329 g329 0 b329 c_bn w=1u l=1u
vg329 g329 0 1.5
vd329 d329 0 1.5
vb329 b329 0 -60
m330 d330 g330 0 b330 c_bn w=1u l=1u
vg330 g330 0 0.1
vd330 d330 0 0.05
vb330 b330 0 -5
m331 d331 g331 0 0 o_bx w=1u l=1u
vg331 g331 0 1.5
vd331 d331 0 1.5
m332 d332 g332 0 b332 o_bx w=1u l=1u
vg332 g332 0 1.5
vd332 d332 0 1.5
vb332 b332 0 -5
m333 d333 g333 0 b333 o_bx w=1u l=1u
vg333 g333 0 1.5
vd333 d333 0 1.5
vb333 b333 0 -20
m334 d334 g334 0 b334 o_bx w=1u l=1u
vg334 g334 0 1.5
vd334 d334 0 1.5
vb334 b334 0 -60
m335 d335 g335 0 b335 o_bx w=1u l=1u
vg335 g335 0 0.1
vd335 d335 0 0.05
vb335 b335 0 -5
m336 d336 g336 0 0 c_bx w=1u l=1u
vg336 g336 0 1.5
vd336 d336 0 1.5
m337 d337 g337 0 b337 c_bx w=1u l=1u
vg337 g337 0 1.5
vd337 d337 0 1.5
vb337 b337 0 -5
m338 d338 g338 0 b338 c_bx w=1u l=1u
vg338 g338 0 1.5
vd338 d338 0 1.5
vb338 b338 0 -20
m339 d339 g339 0 b339 c_bx w=1u l=1u
vg339 g339 0 1.5
vd339 d339 0 1.5
vb339 b339 0 -60
m340 d340 g340 0 b340 c_bx w=1u l=1u
vg340 g340 0 0.1
vd340 d340 0 0.05
vb340 b340 0 -5
m341 d341 g341 0 0 o_bd w=1u l=1u
vg341 g341 0 1.5
vd341 d341 0 1.5
m342 d342 g342 0 b342 o_bd w=1u l=1u
vg342 g342 0 1.5
vd342 d342 0 1.5
vb342 b342 0 -5
m343 d343 g343 0 b343 o_bd w=1u l=1u
vg343 g343 0 1.5
vd343 d343 0 1.5
vb343 b343 0 -20
m344 d344 g344 0 b344 o_bd w=1u l=1u
vg344 g344 0 1.5
vd344 d344 0 1.5
vb344 b344 0 -60
m345 d345 g345 0 b345 o_bd w=1u l=1u
vg345 g345 0 0.1
vd345 d345 0 0.05
vb345 b345 0 -5
m346 d346 g346 0 0 c_bd w=1u l=1u
vg346 g346 0 1.5
vd346 d346 0 1.5
m347 d347 g347 0 b347 c_bd w=1u l=1u
vg347 g347 0 1.5
vd347 d347 0 1.5
vb347 b347 0 -5
m348 d348 g348 0 b348 c_bd w=1u l=1u
vg348 g348 0 1.5
vd348 d348 0 1.5
vb348 b348 0 -20
m349 d349 g349 0 b349 c_bd w=1u l=1u
vg349 g349 0 1.5
vd349 d349 0 1.5
vb349 b349 0 -60
m350 d350 g350 0 b350 c_bd w=1u l=1u
vg350 g350 0 0.1
vd350 d350 0 0.05
vb350 b350 0 -5
m351 d351 g351 0 0 o_bl w=1u l=1u
vg351 g351 0 1.5
vd351 d351 0 1.5
m352 d352 g352 0 b352 o_bl w=1u l=1u
vg352 g352 0 1.5
vd352 d352 0 1.5
vb352 b352 0 -5
m353 d353 g353 0 b353 o_bl w=1u l=1u
vg353 g353 0 1.5
vd353 d353 0 1.5
vb353 b353 0 -20
m354 d354 g354 0 b354 o_bl w=1u l=1u
vg354 g354 0 1.5
vd354 d354 0 1.5
vb354 b354 0 -60
m355 d355 g355 0 b355 o_bl w=1u l=1u
vg355 g355 0 0.1
vd355 d355 0 0.05
vb355 b355 0 -5
m356 d356 g356 0 0 c_bl w=1u l=1u
vg356 g356 0 1.5
vd356 d356 0 1.5
m357 d357 g357 0 b357 c_bl w=1u l=1u
vg357 g357 0 1.5
vd357 d357 0 1.5
vb357 b357 0 -5
m358 d358 g358 0 b358 c_bl w=1u l=1u
vg358 g358 0 1.5
vd358 d358 0 1.5
vb358 b358 0 -20
m359 d359 g359 0 b359 c_bl w=1u l=1u
vg359 g359 0 1.5
vd359 d359 0 1.5
vb359 b359 0 -60
m360 d360 g360 0 b360 c_bl w=1u l=1u
vg360 g360 0 0.1
vd360 d360 0 0.05
vb360 b360 0 -5
m361 d361 g361 0 0 o_bw w=10u l=10u
vg361 g361 0 1.5
vd361 d361 0 1.5
m362 d362 g362 0 b362 o_bw w=10u l=10u
vg362 g362 0 1.5
vd362 d362 0 1.5
vb362 b362 0 -5
m363 d363 g363 0 b363 o_bw w=10u l=10u
vg363 g363 0 1.5
vd363 d363 0 1.5
vb363 b363 0 -20
m364 d364 g364 0 b364 o_bw w=10u l=10u
vg364 g364 0 1.5
vd364 d364 0 1.5
vb364 b364 0 -60
m365 d365 g365 0 b365 o_bw w=10u l=10u
vg365 g365 0 0.1
vd365 d365 0 0.05
vb365 b365 0 -5
m366 d366 g366 0 0 c_bw w=10u l=10u
vg366 g366 0 1.5
vd366 d366 0 1.5
m367 d367 g367 0 b367 c_bw w=10u l=10u
vg367 g367 0 1.5
vd367 d367 0 1.5
vb367 b367 0 -5
m368 d368 g368 0 b368 c_bw w=10u l=10u
vg368 g368 0 1.5
vd368 d368 0 1.5
vb368 b368 0 -20
m369 d369 g369 0 b369 c_bw w=10u l=10u
vg369 g369 0 1.5
vd369 d369 0 1.5
vb369 b369 0 -60
m370 d370 g370 0 b370 c_bw w=10u l=10u
vg370 g370 0 0.1
vd370 d370 0 0.05
vb370 b370 0 -5
m371 d371 g371 0 0 o_bp w=1u l=1u
vg371 g371 0 -1.5
vd371 d371 0 -1.5
m372 d372 g372 0 b372 o_bp w=1u l=1u
vg372 g372 0 -1.5
vd372 d372 0 -1.5
vb372 b372 0 5
m373 d373 g373 0 b373 o_bp w=1u l=1u
vg373 g373 0 -1.5
vd373 d373 0 -1.5
vb373 b373 0 20
m374 d374 g374 0 b374 o_bp w=1u l=1u
vg374 g374 0 -1.5
vd374 d374 0 -1.5
vb374 b374 0 60
m375 d375 g375 0 b375 o_bp w=1u l=1u
vg375 g375 0 -0.1
vd375 d375 0 -0.05
vb375 b375 0 5
m376 d376 g376 0 0 c_bp w=1u l=1u
vg376 g376 0 -1.5
vd376 d376 0 -1.5
m377 d377 g377 0 b377 c_bp w=1u l=1u
vg377 g377 0 -1.5
vd377 d377 0 -1.5
vb377 b377 0 5
m378 d378 g378 0 b378 c_bp w=1u l=1u
vg378 g378 0 -1.5
vd378 d378 0 -1.5
vb378 b378 0 20
m379 d379 g379 0 b379 c_bp w=1u l=1u
vg379 g379 0 -1.5
vd379 d379 0 -1.5
vb379 b379 0 60
m380 d380 g380 0 b380 c_bp w=1u l=1u
vg380 g380 0 -0.1
vd380 d380 0 -0.05
vb380 b380 0 5
m381 d381 g381 0 0 o_b46 w=1u l=1u
vg381 g381 0 1.5
vd381 d381 0 1.5
m382 d382 g382 0 b382 o_b46 w=1u l=1u
vg382 g382 0 1.5
vd382 d382 0 1.5
vb382 b382 0 -5
m383 d383 g383 0 b383 o_b46 w=1u l=1u
vg383 g383 0 1.5
vd383 d383 0 1.5
vb383 b383 0 -20
m384 d384 g384 0 b384 o_b46 w=1u l=1u
vg384 g384 0 1.5
vd384 d384 0 1.5
vb384 b384 0 -60
m385 d385 g385 0 b385 o_b46 w=1u l=1u
vg385 g385 0 0.1
vd385 d385 0 0.05
vb385 b385 0 -5
m386 d386 g386 0 0 c_b46 w=1u l=1u
vg386 g386 0 1.5
vd386 d386 0 1.5
m387 d387 g387 0 b387 c_b46 w=1u l=1u
vg387 g387 0 1.5
vd387 d387 0 1.5
vb387 b387 0 -5
m388 d388 g388 0 b388 c_b46 w=1u l=1u
vg388 g388 0 1.5
vd388 d388 0 1.5
vb388 b388 0 -20
m389 d389 g389 0 b389 c_b46 w=1u l=1u
vg389 g389 0 1.5
vd389 d389 0 1.5
vb389 b389 0 -60
m390 d390 g390 0 b390 c_b46 w=1u l=1u
vg390 g390 0 0.1
vd390 d390 0 0.05
vb390 b390 0 -5
m391 d391 g391 0 0 o_bv0 w=1u l=1u
vg391 g391 0 1.5
vd391 d391 0 1.5
m392 d392 g392 0 b392 o_bv0 w=1u l=1u
vg392 g392 0 1.5
vd392 d392 0 1.5
vb392 b392 0 -5
m393 d393 g393 0 b393 o_bv0 w=1u l=1u
vg393 g393 0 1.5
vd393 d393 0 1.5
vb393 b393 0 -20
m394 d394 g394 0 b394 o_bv0 w=1u l=1u
vg394 g394 0 1.5
vd394 d394 0 1.5
vb394 b394 0 -60
m395 d395 g395 0 b395 o_bv0 w=1u l=1u
vg395 g395 0 0.1
vd395 d395 0 0.05
vb395 b395 0 -5
m396 d396 g396 0 0 c_bv0 w=1u l=1u
vg396 g396 0 1.5
vd396 d396 0 1.5
m397 d397 g397 0 b397 c_bv0 w=1u l=1u
vg397 g397 0 1.5
vd397 d397 0 1.5
vb397 b397 0 -5
m398 d398 g398 0 b398 c_bv0 w=1u l=1u
vg398 g398 0 1.5
vd398 d398 0 1.5
vb398 b398 0 -20
m399 d399 g399 0 b399 c_bv0 w=1u l=1u
vg399 g399 0 1.5
vd399 d399 0 1.5
vb399 b399 0 -60
m400 d400 g400 0 b400 c_bv0 w=1u l=1u
vg400 g400 0 0.1
vd400 d400 0 0.05
vb400 b400 0 -5
m401 d401 g401 0 0 o_bf w=1u l=1u
vg401 g401 0 1.5
vd401 d401 0 1.5
m402 d402 g402 0 b402 o_bf w=1u l=1u
vg402 g402 0 1.5
vd402 d402 0 1.5
vb402 b402 0 -5
m403 d403 g403 0 b403 o_bf w=1u l=1u
vg403 g403 0 1.5
vd403 d403 0 1.5
vb403 b403 0 -20
m404 d404 g404 0 b404 o_bf w=1u l=1u
vg404 g404 0 1.5
vd404 d404 0 1.5
vb404 b404 0 -60
m405 d405 g405 0 b405 o_bf w=1u l=1u
vg405 g405 0 0.1
vd405 d405 0 0.05
vb405 b405 0 -5
m406 d406 g406 0 0 c_bf w=1u l=1u
vg406 g406 0 1.5
vd406 d406 0 1.5
m407 d407 g407 0 b407 c_bf w=1u l=1u
vg407 g407 0 1.5
vd407 d407 0 1.5
vb407 b407 0 -5
m408 d408 g408 0 b408 c_bf w=1u l=1u
vg408 g408 0 1.5
vd408 d408 0 1.5
vb408 b408 0 -20
m409 d409 g409 0 b409 c_bf w=1u l=1u
vg409 g409 0 1.5
vd409 d409 0 1.5
vb409 b409 0 -60
m410 d410 g410 0 b410 c_bf w=1u l=1u
vg410 g410 0 0.1
vd410 d410 0 0.05
vb410 b410 0 -5
m411 d411 g411 0 0 o_bm w=1u l=1u
vg411 g411 0 1.5
vd411 d411 0 1.5
m412 d412 g412 0 b412 o_bm w=1u l=1u
vg412 g412 0 1.5
vd412 d412 0 1.5
vb412 b412 0 -5
m413 d413 g413 0 b413 o_bm w=1u l=1u
vg413 g413 0 1.5
vd413 d413 0 1.5
vb413 b413 0 -20
m414 d414 g414 0 b414 o_bm w=1u l=1u
vg414 g414 0 1.5
vd414 d414 0 1.5
vb414 b414 0 -60
m415 d415 g415 0 b415 o_bm w=1u l=1u
vg415 g415 0 0.1
vd415 d415 0 0.05
vb415 b415 0 -5
m416 d416 g416 0 0 c_bm w=1u l=1u
vg416 g416 0 1.5
vd416 d416 0 1.5
m417 d417 g417 0 b417 c_bm w=1u l=1u
vg417 g417 0 1.5
vd417 d417 0 1.5
vb417 b417 0 -5
m418 d418 g418 0 b418 c_bm w=1u l=1u
vg418 g418 0 1.5
vd418 d418 0 1.5
vb418 b418 0 -20
m419 d419 g419 0 b419 c_bm w=1u l=1u
vg419 g419 0 1.5
vd419 d419 0 1.5
vb419 b419 0 -60
m420 d420 g420 0 b420 c_bm w=1u l=1u
vg420 g420 0 0.1
vd420 d420 0 0.05
vb420 b420 0 -5
m421 d421 g421 0 0 o_bt w=1u l=1u
vg421 g421 0 1.5
vd421 d421 0 1.5
m422 d422 g422 0 b422 o_bt w=1u l=1u
vg422 g422 0 1.5
vd422 d422 0 1.5
vb422 b422 0 -5
m423 d423 g423 0 b423 o_bt w=1u l=1u
vg423 g423 0 1.5
vd423 d423 0 1.5
vb423 b423 0 -20
m424 d424 g424 0 b424 o_bt w=1u l=1u
vg424 g424 0 1.5
vd424 d424 0 1.5
vb424 b424 0 -60
m425 d425 g425 0 b425 o_bt w=1u l=1u
vg425 g425 0 0.1
vd425 d425 0 0.05
vb425 b425 0 -5
m426 d426 g426 0 0 c_bt w=1u l=1u
vg426 g426 0 1.5
vd426 d426 0 1.5
m427 d427 g427 0 b427 c_bt w=1u l=1u
vg427 g427 0 1.5
vd427 d427 0 1.5
vb427 b427 0 -5
m428 d428 g428 0 b428 c_bt w=1u l=1u
vg428 g428 0 1.5
vd428 d428 0 1.5
vb428 b428 0 -20
m429 d429 g429 0 b429 c_bt w=1u l=1u
vg429 g429 0 1.5
vd429 d429 0 1.5
vb429 b429 0 -60
m430 d430 g430 0 b430 c_bt w=1u l=1u
vg430 g430 0 0.1
vd430 d430 0 0.05
vb430 b430 0 -5
m431 d431 g431 0 0 o_bg w=0.5u l=0.15u nf=2 m=3
vg431 g431 0 1.5
vd431 d431 0 1.5
m432 d432 g432 0 b432 o_bg w=0.5u l=0.15u nf=2 m=3
vg432 g432 0 1.5
vd432 d432 0 1.5
vb432 b432 0 -5
m433 d433 g433 0 b433 o_bg w=0.5u l=0.15u nf=2 m=3
vg433 g433 0 1.5
vd433 d433 0 1.5
vb433 b433 0 -20
m434 d434 g434 0 b434 o_bg w=0.5u l=0.15u nf=2 m=3
vg434 g434 0 1.5
vd434 d434 0 1.5
vb434 b434 0 -60
m435 d435 g435 0 b435 o_bg w=0.5u l=0.15u nf=2 m=3
vg435 g435 0 0.1
vd435 d435 0 0.05
vb435 b435 0 -5
m436 d436 g436 0 0 c_bg w=0.5u l=0.15u nf=2 m=3
vg436 g436 0 1.5
vd436 d436 0 1.5
m437 d437 g437 0 b437 c_bg w=0.5u l=0.15u nf=2 m=3
vg437 g437 0 1.5
vd437 d437 0 1.5
vb437 b437 0 -5
m438 d438 g438 0 b438 c_bg w=0.5u l=0.15u nf=2 m=3
vg438 g438 0 1.5
vd438 d438 0 1.5
vb438 b438 0 -20
m439 d439 g439 0 b439 c_bg w=0.5u l=0.15u nf=2 m=3
vg439 g439 0 1.5
vd439 d439 0 1.5
vb439 b439 0 -60
m440 d440 g440 0 b440 c_bg w=0.5u l=0.15u nf=2 m=3
vg440 g440 0 0.1
vd440 d440 0 0.05
vb440 b440 0 -5
m441 d441 g441 0 0 o_bs w=1u l=1u sa=0.5u sb=0.5u sd=0
vg441 g441 0 1.5
vd441 d441 0 1.5
m442 d442 g442 0 b442 o_bs w=1u l=1u sa=0.5u sb=0.5u sd=0
vg442 g442 0 1.5
vd442 d442 0 1.5
vb442 b442 0 -5
m443 d443 g443 0 b443 o_bs w=1u l=1u sa=0.5u sb=0.5u sd=0
vg443 g443 0 1.5
vd443 d443 0 1.5
vb443 b443 0 -20
m444 d444 g444 0 b444 o_bs w=1u l=1u sa=0.5u sb=0.5u sd=0
vg444 g444 0 1.5
vd444 d444 0 1.5
vb444 b444 0 -60
m445 d445 g445 0 b445 o_bs w=1u l=1u sa=0.5u sb=0.5u sd=0
vg445 g445 0 0.1
vd445 d445 0 0.05
vb445 b445 0 -5
m446 d446 g446 0 0 c_bs w=1u l=1u sa=0.5u sb=0.5u sd=0
vg446 g446 0 1.5
vd446 d446 0 1.5
m447 d447 g447 0 b447 c_bs w=1u l=1u sa=0.5u sb=0.5u sd=0
vg447 g447 0 1.5
vd447 d447 0 1.5
vb447 b447 0 -5
m448 d448 g448 0 b448 c_bs w=1u l=1u sa=0.5u sb=0.5u sd=0
vg448 g448 0 1.5
vd448 d448 0 1.5
vb448 b448 0 -20
m449 d449 g449 0 b449 c_bs w=1u l=1u sa=0.5u sb=0.5u sd=0
vg449 g449 0 1.5
vd449 d449 0 1.5
vb449 b449 0 -60
m450 d450 g450 0 b450 c_bs w=1u l=1u sa=0.5u sb=0.5u sd=0
vg450 g450 0 0.1
vd450 d450 0 0.05
vb450 b450 0 -5
m451 d451 g451 0 0 o_bm2 w=1u l=1u
vg451 g451 0 1.5
vd451 d451 0 1.5
m452 d452 g452 0 0 o_bm2 w=1u l=1u
vg452 g452 0 1.5
vd452 d452 0 0.05
m453 d453 g453 0 0 o_bm2 w=1u l=1u
vg453 g453 0 0.1
vd453 d453 0 1.5
m454 d454 g454 0 b454 o_bm2 w=1u l=1u
vg454 g454 0 1.5
vd454 d454 0 1.5
vb454 b454 0 -1
m455 d455 g455 0 b455 o_bm2 w=1u l=1u
vg455 g455 0 3
vd455 d455 0 0.05
vb455 b455 0 0.5
m456 d456 g456 0 0 c_bm2 w=1u l=1u
vg456 g456 0 1.5
vd456 d456 0 1.5
m457 d457 g457 0 0 c_bm2 w=1u l=1u
vg457 g457 0 1.5
vd457 d457 0 0.05
m458 d458 g458 0 0 c_bm2 w=1u l=1u
vg458 g458 0 0.1
vd458 d458 0 1.5
m459 d459 g459 0 b459 c_bm2 w=1u l=1u
vg459 g459 0 1.5
vd459 d459 0 1.5
vb459 b459 0 -1
m460 d460 g460 0 b460 c_bm2 w=1u l=1u
vg460 g460 0 3
vd460 d460 0 0.05
vb460 b460 0 0.5
m461 d461 g461 0 0 o_bdv w=1u l=1u delvto=0.05
vg461 g461 0 1.5
vd461 d461 0 1.5
m462 d462 g462 0 b462 o_bdv w=1u l=1u delvto=0.05
vg462 g462 0 1.5
vd462 d462 0 1.5
vb462 b462 0 -5
m463 d463 g463 0 b463 o_bdv w=1u l=1u delvto=0.05
vg463 g463 0 1.5
vd463 d463 0 1.5
vb463 b463 0 -20
m464 d464 g464 0 b464 o_bdv w=1u l=1u delvto=0.05
vg464 g464 0 1.5
vd464 d464 0 1.5
vb464 b464 0 -60
m465 d465 g465 0 b465 o_bdv w=1u l=1u delvto=0.05
vg465 g465 0 0.1
vd465 d465 0 0.05
vb465 b465 0 -5
m466 d466 g466 0 0 c_bdv w=1u l=1u delvto=0.05
vg466 g466 0 1.5
vd466 d466 0 1.5
m467 d467 g467 0 b467 c_bdv w=1u l=1u delvto=0.05
vg467 g467 0 1.5
vd467 d467 0 1.5
vb467 b467 0 -5
m468 d468 g468 0 b468 c_bdv w=1u l=1u delvto=0.05
vg468 g468 0 1.5
vd468 d468 0 1.5
vb468 b468 0 -20
m469 d469 g469 0 b469 c_bdv w=1u l=1u delvto=0.05
vg469 g469 0 1.5
vd469 d469 0 1.5
vb469 b469 0 -60
m470 d470 g470 0 b470 c_bdv w=1u l=1u delvto=0.05
vg470 g470 0 0.1
vd470 d470 0 0.05
vb470 b470 0 -5
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[id] @m69[gm] @m69[gds] @m69[gmbs] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[id] @m70[gm] @m70[gds] @m70[gmbs] @m71[vth] @m71[vgsteff] @m71[vdsat] @m71[vdseff] @m71[id] @m71[gm] @m71[gds] @m71[gmbs] @m72[vth] @m72[vgsteff] @m72[vdsat] @m72[vdseff] @m72[id] @m72[gm] @m72[gds] @m72[gmbs] @m73[vth] @m73[vgsteff] @m73[vdsat] @m73[vdseff] @m73[id] @m73[gm] @m73[gds] @m73[gmbs] @m74[vth] @m74[vgsteff] @m74[vdsat] @m74[vdseff] @m74[id] @m74[gm] @m74[gds] @m74[gmbs] @m75[vth] @m75[vgsteff] @m75[vdsat] @m75[vdseff] @m75[id] @m75[gm] @m75[gds] @m75[gmbs] @m76[vth] @m76[vgsteff] @m76[vdsat] @m76[vdseff] @m76[id] @m76[gm] @m76[gds] @m76[gmbs] @m77[vth] @m77[vgsteff] @m77[vdsat] @m77[vdseff] @m77[id] @m77[gm] @m77[gds] @m77[gmbs] @m78[vth] @m78[vgsteff] @m78[vdsat] @m78[vdseff] @m78[id] @m78[gm] @m78[gds] @m78[gmbs] @m79[vth] @m79[vgsteff] @m79[vdsat] @m79[vdseff] @m79[id] @m79[gm] @m79[gds] @m79[gmbs] @m80[vth] @m80[vgsteff] @m80[vdsat] @m80[vdseff] @m80[id] @m80[gm] @m80[gds] @m80[gmbs] @m81[vth] @m81[vgsteff] @m81[vdsat] @m81[vdseff] @m81[id] @m81[gm] @m81[gds] @m81[gmbs] @m82[vth] @m82[vgsteff] @m82[vdsat] @m82[vdseff] @m82[id] @m82[gm] @m82[gds] @m82[gmbs] @m83[vth] @m83[vgsteff] @m83[vdsat] @m83[vdseff] @m83[id] @m83[gm] @m83[gds] @m83[gmbs] @m84[vth] @m84[vgsteff] @m84[vdsat] @m84[vdseff] @m84[id] @m84[gm] @m84[gds] @m84[gmbs] @m85[vth] @m85[vgsteff] @m85[vdsat] @m85[vdseff] @m85[id] @m85[gm] @m85[gds] @m85[gmbs] @m86[vth] @m86[vgsteff] @m86[vdsat] @m86[vdseff] @m86[id] @m86[gm] @m86[gds] @m86[gmbs] @m87[vth] @m87[vgsteff] @m87[vdsat] @m87[vdseff] @m87[id] @m87[gm] @m87[gds] @m87[gmbs] @m88[vth] @m88[vgsteff] @m88[vdsat] @m88[vdseff] @m88[id] @m88[gm] @m88[gds] @m88[gmbs] @m89[vth] @m89[vgsteff] @m89[vdsat] @m89[vdseff] @m89[id] @m89[gm] @m89[gds] @m89[gmbs] @m90[vth] @m90[vgsteff] @m90[vdsat] @m90[vdseff] @m90[id] @m90[gm] @m90[gds] @m90[gmbs] @m91[vth] @m91[vgsteff] @m91[vdsat] @m91[vdseff] @m91[id] @m91[gm] @m91[gds] @m91[gmbs] @m92[vth] @m92[vgsteff] @m92[vdsat] @m92[vdseff] @m92[id] @m92[gm] @m92[gds] @m92[gmbs] @m93[vth] @m93[vgsteff] @m93[vdsat] @m93[vdseff] @m93[id] @m93[gm] @m93[gds] @m93[gmbs] @m94[vth] @m94[vgsteff] @m94[vdsat] @m94[vdseff] @m94[id] @m94[gm] @m94[gds] @m94[gmbs] @m95[vth] @m95[vgsteff] @m95[vdsat] @m95[vdseff] @m95[id] @m95[gm] @m95[gds] @m95[gmbs] @m96[vth] @m96[vgsteff] @m96[vdsat] @m96[vdseff] @m96[id] @m96[gm] @m96[gds] @m96[gmbs] @m97[vth] @m97[vgsteff] @m97[vdsat] @m97[vdseff] @m97[id] @m97[gm] @m97[gds] @m97[gmbs] @m98[vth] @m98[vgsteff] @m98[vdsat] @m98[vdseff] @m98[id] @m98[gm] @m98[gds] @m98[gmbs] @m99[vth] @m99[vgsteff] @m99[vdsat] @m99[vdseff] @m99[id] @m99[gm] @m99[gds] @m99[gmbs] @m100[vth] @m100[vgsteff] @m100[vdsat] @m100[vdseff] @m100[id] @m100[gm] @m100[gds] @m100[gmbs] @m101[vth] @m101[vgsteff] @m101[vdsat] @m101[vdseff] @m101[id] @m101[gm] @m101[gds] @m101[gmbs] @m102[vth] @m102[vgsteff] @m102[vdsat] @m102[vdseff] @m102[id] @m102[gm] @m102[gds] @m102[gmbs] @m103[vth] @m103[vgsteff] @m103[vdsat] @m103[vdseff] @m103[id] @m103[gm] @m103[gds] @m103[gmbs] @m104[vth] @m104[vgsteff] @m104[vdsat] @m104[vdseff] @m104[id] @m104[gm] @m104[gds] @m104[gmbs] @m105[vth] @m105[vgsteff] @m105[vdsat] @m105[vdseff] @m105[id] @m105[gm] @m105[gds] @m105[gmbs] @m106[vth] @m106[vgsteff] @m106[vdsat] @m106[vdseff] @m106[id] @m106[gm] @m106[gds] @m106[gmbs] @m107[vth] @m107[vgsteff] @m107[vdsat] @m107[vdseff] @m107[id] @m107[gm] @m107[gds] @m107[gmbs] @m108[vth] @m108[vgsteff] @m108[vdsat] @m108[vdseff] @m108[id] @m108[gm] @m108[gds] @m108[gmbs] @m109[vth] @m109[vgsteff] @m109[vdsat] @m109[vdseff] @m109[id] @m109[gm] @m109[gds] @m109[gmbs] @m110[vth] @m110[vgsteff] @m110[vdsat] @m110[vdseff] @m110[id] @m110[gm] @m110[gds] @m110[gmbs] @m111[vth] @m111[vgsteff] @m111[vdsat] @m111[vdseff] @m111[id] @m111[gm] @m111[gds] @m111[gmbs] @m112[vth] @m112[vgsteff] @m112[vdsat] @m112[vdseff] @m112[id] @m112[gm] @m112[gds] @m112[gmbs] @m113[vth] @m113[vgsteff] @m113[vdsat] @m113[vdseff] @m113[id] @m113[gm] @m113[gds] @m113[gmbs] @m114[vth] @m114[vgsteff] @m114[vdsat] @m114[vdseff] @m114[id] @m114[gm] @m114[gds] @m114[gmbs] @m115[vth] @m115[vgsteff] @m115[vdsat] @m115[vdseff] @m115[id] @m115[gm] @m115[gds] @m115[gmbs] @m116[vth] @m116[vgsteff] @m116[vdsat] @m116[vdseff] @m116[id] @m116[gm] @m116[gds] @m116[gmbs] @m117[vth] @m117[vgsteff] @m117[vdsat] @m117[vdseff] @m117[id] @m117[gm] @m117[gds] @m117[gmbs] @m118[vth] @m118[vgsteff] @m118[vdsat] @m118[vdseff] @m118[id] @m118[gm] @m118[gds] @m118[gmbs] @m119[vth] @m119[vgsteff] @m119[vdsat] @m119[vdseff] @m119[id] @m119[gm] @m119[gds] @m119[gmbs] @m120[vth] @m120[vgsteff] @m120[vdsat] @m120[vdseff] @m120[id] @m120[gm] @m120[gds] @m120[gmbs] @m121[vth] @m121[vgsteff] @m121[vdsat] @m121[vdseff] @m121[id] @m121[gm] @m121[gds] @m121[gmbs] @m122[vth] @m122[vgsteff] @m122[vdsat] @m122[vdseff] @m122[id] @m122[gm] @m122[gds] @m122[gmbs] @m123[vth] @m123[vgsteff] @m123[vdsat] @m123[vdseff] @m123[id] @m123[gm] @m123[gds] @m123[gmbs] @m124[vth] @m124[vgsteff] @m124[vdsat] @m124[vdseff] @m124[id] @m125[vth] @m125[vgsteff] @m125[vdsat] @m125[vdseff] @m125[id] @m125[gm] @m125[gds] @m125[gmbs] @m126[vth] @m126[vgsteff] @m126[vdsat] @m126[vdseff] @m126[id] @m126[gm] @m126[gds] @m126[gmbs] @m127[vth] @m127[vgsteff] @m127[vdsat] @m127[vdseff] @m127[id] @m127[gm] @m127[gds] @m127[gmbs] @m128[vth] @m128[vgsteff] @m128[vdsat] @m128[vdseff] @m128[id] @m128[gm] @m128[gds] @m128[gmbs] @m129[vth] @m129[vgsteff] @m129[vdsat] @m129[vdseff] @m129[id] @m130[vth] @m130[vgsteff] @m130[vdsat] @m130[vdseff] @m130[id] @m130[gm] @m130[gds] @m130[gmbs] @m131[vth] @m131[vgsteff] @m131[vdsat] @m131[vdseff] @m131[id] @m131[gm] @m131[gds] @m131[gmbs] @m132[vth] @m132[vgsteff] @m132[vdsat] @m132[vdseff] @m132[id] @m132[gm] @m132[gds] @m132[gmbs] @m133[vth] @m133[vgsteff] @m133[vdsat] @m133[vdseff] @m133[id] @m133[gm] @m133[gds] @m133[gmbs] @m134[vth] @m134[vgsteff] @m134[vdsat] @m134[vdseff] @m134[id] @m134[gm] @m134[gds] @m134[gmbs] @m135[vth] @m135[vgsteff] @m135[vdsat] @m135[vdseff] @m135[id] @m135[gm] @m135[gds] @m135[gmbs] @m136[vth] @m136[vgsteff] @m136[vdsat] @m136[vdseff] @m136[id] @m136[gm] @m136[gds] @m136[gmbs] @m137[vth] @m137[vgsteff] @m137[vdsat] @m137[vdseff] @m137[id] @m137[gm] @m137[gds] @m137[gmbs] @m138[vth] @m138[vgsteff] @m138[vdsat] @m138[vdseff] @m138[id] @m138[gm] @m138[gds] @m138[gmbs] @m139[vth] @m139[vgsteff] @m139[vdsat] @m139[vdseff] @m139[id] @m139[gm] @m139[gds] @m139[gmbs] @m140[vth] @m140[vgsteff] @m140[vdsat] @m140[vdseff] @m140[id] @m140[gm] @m140[gds] @m140[gmbs] @m141[vth] @m141[vgsteff] @m141[vdsat] @m141[vdseff] @m141[id] @m141[gm] @m141[gds] @m141[gmbs] @m142[vth] @m142[vgsteff] @m142[vdsat] @m142[vdseff] @m142[id] @m142[gm] @m142[gds] @m142[gmbs] @m143[vth] @m143[vgsteff] @m143[vdsat] @m143[vdseff] @m143[id] @m143[gm] @m143[gds] @m143[gmbs] @m144[vth] @m144[vgsteff] @m144[vdsat] @m144[vdseff] @m144[id] @m144[gm] @m144[gds] @m144[gmbs] @m145[vth] @m145[vgsteff] @m145[vdsat] @m145[vdseff] @m145[id] @m145[gm] @m145[gds] @m145[gmbs] @m146[vth] @m146[vgsteff] @m146[vdsat] @m146[vdseff] @m146[id] @m146[gm] @m146[gds] @m146[gmbs] @m147[vth] @m147[vgsteff] @m147[vdsat] @m147[vdseff] @m147[id] @m147[gm] @m147[gds] @m147[gmbs] @m148[vth] @m148[vgsteff] @m148[vdsat] @m148[vdseff] @m148[id] @m148[gm] @m148[gds] @m148[gmbs] @m149[vth] @m149[vgsteff] @m149[vdsat] @m149[vdseff] @m149[id] @m149[gm] @m149[gds] @m149[gmbs] @m150[vth] @m150[vgsteff] @m150[vdsat] @m150[vdseff] @m150[id] @m150[gm] @m150[gds] @m150[gmbs] @m151[vth] @m151[vgsteff] @m151[vdsat] @m151[vdseff] @m151[id] @m151[gm] @m151[gds] @m151[gmbs] @m152[vth] @m152[vgsteff] @m152[vdsat] @m152[vdseff] @m152[id] @m152[gm] @m152[gds] @m152[gmbs] @m153[vth] @m153[vgsteff] @m153[vdsat] @m153[vdseff] @m153[id] @m153[gm] @m153[gds] @m153[gmbs] @m154[vth] @m154[vgsteff] @m154[vdsat] @m154[vdseff] @m154[id] @m154[gm] @m154[gds] @m154[gmbs] @m155[vth] @m155[vgsteff] @m155[vdsat] @m155[vdseff] @m155[id] @m155[gm] @m155[gds] @m155[gmbs] @m156[vth] @m156[vgsteff] @m156[vdsat] @m156[vdseff] @m156[id] @m156[gm] @m156[gds] @m156[gmbs] @m157[vth] @m157[vgsteff] @m157[vdsat] @m157[vdseff] @m157[id] @m157[gm] @m157[gds] @m157[gmbs] @m158[vth] @m158[vgsteff] @m158[vdsat] @m158[vdseff] @m158[id] @m158[gm] @m158[gds] @m158[gmbs] @m159[vth] @m159[vgsteff] @m159[vdsat] @m159[vdseff] @m159[id] @m159[gm] @m159[gds] @m159[gmbs] @m160[vth] @m160[vgsteff] @m160[vdsat] @m160[vdseff] @m160[id] @m160[gm] @m160[gds] @m160[gmbs] @m161[vth] @m161[vgsteff] @m161[vdsat] @m161[vdseff] @m161[id] @m161[gm] @m161[gds] @m161[gmbs] @m162[vth] @m162[vgsteff] @m162[vdsat] @m162[vdseff] @m162[id] @m162[gm] @m162[gds] @m162[gmbs] @m163[vth] @m163[vgsteff] @m163[vdsat] @m163[vdseff] @m163[id] @m163[gm] @m163[gds] @m163[gmbs] @m164[vth] @m164[vgsteff] @m164[vdsat] @m164[vdseff] @m164[id] @m164[gm] @m164[gds] @m164[gmbs] @m165[vth] @m165[vgsteff] @m165[vdsat] @m165[vdseff] @m165[id] @m165[gm] @m165[gds] @m165[gmbs] @m166[vth] @m166[vgsteff] @m166[vdsat] @m166[vdseff] @m166[id] @m166[gm] @m166[gds] @m166[gmbs] @m167[vth] @m167[vgsteff] @m167[vdsat] @m167[vdseff] @m167[id] @m167[gm] @m167[gds] @m167[gmbs] @m168[vth] @m168[vgsteff] @m168[vdsat] @m168[vdseff] @m168[id] @m168[gm] @m168[gds] @m168[gmbs] @m169[vth] @m169[vgsteff] @m169[vdsat] @m169[vdseff] @m169[id] @m169[gm] @m169[gds] @m169[gmbs] @m170[vth] @m170[vgsteff] @m170[vdsat] @m170[vdseff] @m170[id] @m170[gm] @m170[gds] @m170[gmbs] @m171[vth] @m171[vgsteff] @m171[vdsat] @m171[vdseff] @m171[id] @m171[gm] @m171[gds] @m171[gmbs] @m172[vth] @m172[vgsteff] @m172[vdsat] @m172[vdseff] @m172[id] @m172[gm] @m172[gds] @m172[gmbs] @m173[vth] @m173[vgsteff] @m173[vdsat] @m173[vdseff] @m173[id] @m173[gm] @m173[gds] @m173[gmbs] @m174[vth] @m174[vgsteff] @m174[vdsat] @m174[vdseff] @m174[id] @m174[gm] @m174[gds] @m174[gmbs] @m175[vth] @m175[vgsteff] @m175[vdsat] @m175[vdseff] @m175[id] @m175[gm] @m175[gds] @m175[gmbs] @m176[vth] @m176[vgsteff] @m176[vdsat] @m176[vdseff] @m176[id] @m176[gm] @m176[gds] @m176[gmbs] @m177[vth] @m177[vgsteff] @m177[vdsat] @m177[vdseff] @m177[id] @m177[gm] @m177[gds] @m177[gmbs] @m178[vth] @m178[vgsteff] @m178[vdsat] @m178[vdseff] @m178[id] @m178[gm] @m178[gds] @m178[gmbs] @m179[vth] @m179[vgsteff] @m179[vdsat] @m179[vdseff] @m179[id] @m179[gm] @m179[gds] @m179[gmbs] @m180[vth] @m180[vgsteff] @m180[vdsat] @m180[vdseff] @m180[id] @m180[gm] @m180[gds] @m180[gmbs] @m181[vth] @m181[vgsteff] @m181[vdsat] @m181[vdseff] @m181[id] @m181[gm] @m181[gds] @m181[gmbs] @m182[vth] @m182[vgsteff] @m182[vdsat] @m182[vdseff] @m182[id] @m182[gm] @m182[gds] @m182[gmbs] @m183[vth] @m183[vgsteff] @m183[vdsat] @m183[vdseff] @m183[id] @m183[gm] @m183[gds] @m183[gmbs] @m184[vth] @m184[vgsteff] @m184[vdsat] @m184[vdseff] @m184[id] @m184[gm] @m184[gds] @m184[gmbs] @m185[vth] @m185[vgsteff] @m185[vdsat] @m185[vdseff] @m185[id] @m185[gm] @m185[gds] @m185[gmbs] @m186[vth] @m186[vgsteff] @m186[vdsat] @m186[vdseff] @m186[id] @m186[gm] @m186[gds] @m186[gmbs] @m187[vth] @m187[vgsteff] @m187[vdsat] @m187[vdseff] @m187[id] @m187[gm] @m187[gds] @m187[gmbs] @m188[vth] @m188[vgsteff] @m188[vdsat] @m188[vdseff] @m188[id] @m188[gm] @m188[gds] @m188[gmbs] @m189[vth] @m189[vgsteff] @m189[vdsat] @m189[vdseff] @m189[id] @m189[gm] @m189[gds] @m189[gmbs] @m190[vth] @m190[vgsteff] @m190[vdsat] @m190[vdseff] @m190[id] @m190[gm] @m190[gds] @m190[gmbs] @m191[vth] @m191[vgsteff] @m191[vdsat] @m191[vdseff] @m191[id] @m191[gm] @m191[gds] @m191[gmbs] @m192[vth] @m192[vgsteff] @m192[vdsat] @m192[vdseff] @m192[id] @m192[gm] @m192[gds] @m192[gmbs] @m193[vth] @m193[vgsteff] @m193[vdsat] @m193[vdseff] @m193[id] @m193[gm] @m193[gds] @m193[gmbs] @m194[vth] @m194[vgsteff] @m194[vdsat] @m194[vdseff] @m194[id] @m194[gm] @m194[gds] @m194[gmbs] @m195[vth] @m195[vgsteff] @m195[vdsat] @m195[vdseff] @m195[id] @m195[gm] @m195[gds] @m195[gmbs] @m196[vth] @m196[vgsteff] @m196[vdsat] @m196[vdseff] @m196[id] @m196[gm] @m196[gds] @m196[gmbs] @m197[vth] @m197[vgsteff] @m197[vdsat] @m197[vdseff] @m197[id] @m197[gm] @m197[gds] @m197[gmbs] @m198[vth] @m198[vgsteff] @m198[vdsat] @m198[vdseff] @m198[id] @m198[gm] @m198[gds] @m198[gmbs] @m199[vth] @m199[vgsteff] @m199[vdsat] @m199[vdseff] @m199[id] @m199[gm] @m199[gds] @m199[gmbs] @m200[vth] @m200[vgsteff] @m200[vdsat] @m200[vdseff] @m200[id] @m200[gm] @m200[gds] @m200[gmbs] @m201[vth] @m201[vgsteff] @m201[vdsat] @m201[vdseff] @m201[id] @m201[gm] @m201[gds] @m201[gmbs] @m202[vth] @m202[vgsteff] @m202[vdsat] @m202[vdseff] @m202[id] @m202[gm] @m202[gds] @m202[gmbs] @m203[vth] @m203[vgsteff] @m203[vdsat] @m203[vdseff] @m203[id] @m203[gm] @m203[gds] @m203[gmbs] @m204[vth] @m204[vgsteff] @m204[vdsat] @m204[vdseff] @m204[id] @m204[gm] @m204[gds] @m204[gmbs] @m205[vth] @m205[vgsteff] @m205[vdsat] @m205[vdseff] @m205[id] @m205[gm] @m205[gds] @m205[gmbs] @m206[vth] @m206[vgsteff] @m206[vdsat] @m206[vdseff] @m206[id] @m206[gm] @m206[gds] @m206[gmbs] @m207[vth] @m207[vgsteff] @m207[vdsat] @m207[vdseff] @m207[id] @m207[gm] @m207[gds] @m207[gmbs] @m208[vth] @m208[vgsteff] @m208[vdsat] @m208[vdseff] @m208[id] @m208[gm] @m208[gds] @m208[gmbs] @m209[vth] @m209[vgsteff] @m209[vdsat] @m209[vdseff] @m209[id] @m209[gm] @m209[gds] @m209[gmbs] @m210[vth] @m210[vgsteff] @m210[vdsat] @m210[vdseff] @m210[id] @m210[gm] @m210[gds] @m210[gmbs] @m211[vth] @m211[vgsteff] @m211[vdsat] @m211[vdseff] @m211[id] @m211[gm] @m211[gds] @m211[gmbs] @m212[vth] @m212[vgsteff] @m212[vdsat] @m212[vdseff] @m212[id] @m212[gm] @m212[gds] @m212[gmbs] @m213[vth] @m213[vgsteff] @m213[vdsat] @m213[vdseff] @m213[id] @m213[gm] @m213[gds] @m213[gmbs] @m214[vth] @m214[vgsteff] @m214[vdsat] @m214[vdseff] @m214[id] @m214[gm] @m214[gds] @m214[gmbs] @m215[vth] @m215[vgsteff] @m215[vdsat] @m215[vdseff] @m215[id] @m215[gm] @m215[gds] @m215[gmbs] @m216[vth] @m216[vgsteff] @m216[vdsat] @m216[vdseff] @m216[id] @m216[gm] @m216[gds] @m216[gmbs] @m217[vth] @m217[vgsteff] @m217[vdsat] @m217[vdseff] @m217[id] @m217[gm] @m217[gds] @m217[gmbs] @m218[vth] @m218[vgsteff] @m218[vdsat] @m218[vdseff] @m218[id] @m218[gm] @m218[gds] @m218[gmbs] @m219[vth] @m219[vgsteff] @m219[vdsat] @m219[vdseff] @m219[id] @m219[gm] @m219[gds] @m219[gmbs] @m220[vth] @m220[vgsteff] @m220[vdsat] @m220[vdseff] @m220[id] @m220[gm] @m220[gds] @m220[gmbs] @m221[vth] @m221[vgsteff] @m221[vdsat] @m221[vdseff] @m221[id] @m221[gm] @m221[gds] @m221[gmbs] @m222[vth] @m222[vgsteff] @m222[vdsat] @m222[vdseff] @m222[id] @m222[gm] @m222[gds] @m222[gmbs] @m223[vth] @m223[vgsteff] @m223[vdsat] @m223[vdseff] @m223[id] @m223[gm] @m223[gds] @m223[gmbs] @m224[vth] @m224[vgsteff] @m224[vdsat] @m224[vdseff] @m224[id] @m224[gm] @m224[gds] @m224[gmbs] @m225[vth] @m225[vgsteff] @m225[vdsat] @m225[vdseff] @m225[id] @m225[gm] @m225[gds] @m225[gmbs] @m226[vth] @m226[vgsteff] @m226[vdsat] @m226[vdseff] @m226[id] @m226[gm] @m226[gds] @m226[gmbs] @m227[vth] @m227[vgsteff] @m227[vdsat] @m227[vdseff] @m227[id] @m227[gm] @m227[gds] @m227[gmbs] @m228[vth] @m228[vgsteff] @m228[vdsat] @m228[vdseff] @m228[id] @m228[gm] @m228[gds] @m228[gmbs] @m229[vth] @m229[vgsteff] @m229[vdsat] @m229[vdseff] @m229[id] @m229[gm] @m229[gds] @m229[gmbs] @m230[vth] @m230[vgsteff] @m230[vdsat] @m230[vdseff] @m230[id] @m230[gm] @m230[gds] @m230[gmbs] @m231[vth] @m231[vgsteff] @m231[vdsat] @m231[vdseff] @m231[id] @m231[gm] @m231[gds] @m231[gmbs] @m232[vth] @m232[vgsteff] @m232[vdsat] @m232[vdseff] @m232[id] @m232[gm] @m232[gds] @m232[gmbs] @m233[vth] @m233[vgsteff] @m233[vdsat] @m233[vdseff] @m233[id] @m233[gm] @m233[gds] @m233[gmbs] @m234[vth] @m234[vgsteff] @m234[vdsat] @m234[vdseff] @m234[id] @m234[gm] @m234[gds] @m234[gmbs] @m235[vth] @m235[vgsteff] @m235[vdsat] @m235[vdseff] @m235[id] @m235[gm] @m235[gds] @m235[gmbs] @m236[vth] @m236[vgsteff] @m236[vdsat] @m236[vdseff] @m236[id] @m236[gm] @m236[gds] @m236[gmbs] @m237[vth] @m237[vgsteff] @m237[vdsat] @m237[vdseff] @m237[id] @m237[gm] @m237[gds] @m237[gmbs] @m238[vth] @m238[vgsteff] @m238[vdsat] @m238[vdseff] @m238[id] @m238[gm] @m238[gds] @m238[gmbs] @m239[vth] @m239[vgsteff] @m239[vdsat] @m239[vdseff] @m239[id] @m239[gm] @m239[gds] @m239[gmbs] @m240[vth] @m240[vgsteff] @m240[vdsat] @m240[vdseff] @m240[id] @m240[gm] @m240[gds] @m240[gmbs] @m241[vth] @m241[vgsteff] @m241[vdsat] @m241[vdseff] @m241[id] @m241[gm] @m241[gds] @m241[gmbs] @m242[vth] @m242[vgsteff] @m242[vdsat] @m242[vdseff] @m242[id] @m242[gm] @m242[gds] @m242[gmbs] @m243[vth] @m243[vgsteff] @m243[vdsat] @m243[vdseff] @m243[id] @m243[gm] @m243[gds] @m243[gmbs] @m244[vth] @m244[vgsteff] @m244[vdsat] @m244[vdseff] @m244[id] @m244[gm] @m244[gds] @m244[gmbs] @m245[vth] @m245[vgsteff] @m245[vdsat] @m245[vdseff] @m245[id] @m245[gm] @m245[gds] @m245[gmbs] @m246[vth] @m246[vgsteff] @m246[vdsat] @m246[vdseff] @m246[id] @m246[gm] @m246[gds] @m246[gmbs] @m247[vth] @m247[vgsteff] @m247[vdsat] @m247[vdseff] @m247[id] @m247[gm] @m247[gds] @m247[gmbs] @m248[vth] @m248[vgsteff] @m248[vdsat] @m248[vdseff] @m248[id] @m248[gm] @m248[gds] @m248[gmbs] @m249[vth] @m249[vgsteff] @m249[vdsat] @m249[vdseff] @m249[id] @m249[gm] @m249[gds] @m249[gmbs] @m250[vth] @m250[vgsteff] @m250[vdsat] @m250[vdseff] @m250[id] @m250[gm] @m250[gds] @m250[gmbs] @m251[vth] @m251[vgsteff] @m251[vdsat] @m251[vdseff] @m251[id] @m251[gm] @m251[gds] @m251[gmbs] @m252[vth] @m252[vgsteff] @m252[vdsat] @m252[vdseff] @m252[id] @m252[gm] @m252[gds] @m252[gmbs] @m253[vth] @m253[vgsteff] @m253[vdsat] @m253[vdseff] @m253[id] @m253[gm] @m253[gds] @m253[gmbs] @m254[vth] @m254[vgsteff] @m254[vdsat] @m254[vdseff] @m254[id] @m254[gm] @m254[gds] @m254[gmbs] @m255[vth] @m255[vgsteff] @m255[vdsat] @m255[vdseff] @m255[id] @m255[gm] @m255[gds] @m255[gmbs] @m256[vth] @m256[vgsteff] @m256[vdsat] @m256[vdseff] @m256[id] @m256[gm] @m256[gds] @m256[gmbs] @m257[vth] @m257[vgsteff] @m257[vdsat] @m257[vdseff] @m257[id] @m257[gm] @m257[gds] @m257[gmbs] @m258[vth] @m258[vgsteff] @m258[vdsat] @m258[vdseff] @m258[id] @m258[gm] @m258[gds] @m258[gmbs] @m259[vth] @m259[vgsteff] @m259[vdsat] @m259[vdseff] @m259[id] @m259[gm] @m259[gds] @m259[gmbs] @m260[vth] @m260[vgsteff] @m260[vdsat] @m260[vdseff] @m260[id] @m260[gm] @m260[gds] @m260[gmbs] @m261[vth] @m261[vgsteff] @m261[vdsat] @m261[vdseff] @m261[id] @m261[gm] @m261[gds] @m261[gmbs] @m262[vth] @m262[vgsteff] @m262[vdsat] @m262[vdseff] @m262[id] @m262[gm] @m262[gds] @m262[gmbs] @m263[vth] @m263[vgsteff] @m263[vdsat] @m263[vdseff] @m263[id] @m263[gm] @m263[gds] @m263[gmbs] @m264[vth] @m264[vgsteff] @m264[vdsat] @m264[vdseff] @m264[id] @m264[gm] @m264[gds] @m264[gmbs] @m265[vth] @m265[vgsteff] @m265[vdsat] @m265[vdseff] @m265[id] @m265[gm] @m265[gds] @m265[gmbs] @m266[vth] @m266[vgsteff] @m266[vdsat] @m266[vdseff] @m266[id] @m266[gm] @m266[gds] @m266[gmbs] @m267[vth] @m267[vgsteff] @m267[vdsat] @m267[vdseff] @m267[id] @m267[gm] @m267[gds] @m267[gmbs] @m268[vth] @m268[vgsteff] @m268[vdsat] @m268[vdseff] @m268[id] @m268[gm] @m268[gds] @m268[gmbs] @m269[vth] @m269[vgsteff] @m269[vdsat] @m269[vdseff] @m269[id] @m269[gm] @m269[gds] @m269[gmbs] @m270[vth] @m270[vgsteff] @m270[vdsat] @m270[vdseff] @m270[id] @m270[gm] @m270[gds] @m270[gmbs] @m271[vth] @m271[vgsteff] @m271[vdsat] @m271[vdseff] @m271[id] @m271[gm] @m271[gds] @m271[gmbs] @m272[vth] @m272[vgsteff] @m272[vdsat] @m272[vdseff] @m272[id] @m272[gm] @m272[gds] @m272[gmbs] @m273[vth] @m273[vgsteff] @m273[vdsat] @m273[vdseff] @m273[id] @m273[gm] @m273[gds] @m273[gmbs] @m274[vth] @m274[vgsteff] @m274[vdsat] @m274[vdseff] @m274[id] @m274[gm] @m274[gds] @m274[gmbs] @m275[vth] @m275[vgsteff] @m275[vdsat] @m275[vdseff] @m275[id] @m275[gm] @m275[gds] @m275[gmbs] @m276[vth] @m276[vgsteff] @m276[vdsat] @m276[vdseff] @m276[id] @m276[gm] @m276[gds] @m276[gmbs] @m277[vth] @m277[vgsteff] @m277[vdsat] @m277[vdseff] @m277[id] @m277[gm] @m277[gds] @m277[gmbs] @m278[vth] @m278[vgsteff] @m278[vdsat] @m278[vdseff] @m278[id] @m278[gm] @m278[gds] @m278[gmbs] @m279[vth] @m279[vgsteff] @m279[vdsat] @m279[vdseff] @m279[id] @m279[gm] @m279[gds] @m279[gmbs] @m280[vth] @m280[vgsteff] @m280[vdsat] @m280[vdseff] @m280[id] @m280[gm] @m280[gds] @m280[gmbs] @m281[vth] @m281[vgsteff] @m281[vdsat] @m281[vdseff] @m281[id] @m281[gm] @m281[gds] @m281[gmbs] @m282[vth] @m282[vgsteff] @m282[vdsat] @m282[vdseff] @m282[id] @m282[gm] @m282[gds] @m282[gmbs] @m283[vth] @m283[vgsteff] @m283[vdsat] @m283[vdseff] @m283[id] @m283[gm] @m283[gds] @m283[gmbs] @m284[vth] @m284[vgsteff] @m284[vdsat] @m284[vdseff] @m284[id] @m285[vth] @m285[vgsteff] @m285[vdsat] @m285[vdseff] @m285[id] @m285[gm] @m285[gds] @m285[gmbs] @m286[vth] @m286[vgsteff] @m286[vdsat] @m286[vdseff] @m286[id] @m286[gm] @m286[gds] @m286[gmbs] @m287[vth] @m287[vgsteff] @m287[vdsat] @m287[vdseff] @m287[id] @m287[gm] @m287[gds] @m287[gmbs] @m288[vth] @m288[vgsteff] @m288[vdsat] @m288[vdseff] @m288[id] @m288[gm] @m288[gds] @m288[gmbs] @m289[vth] @m289[vgsteff] @m289[vdsat] @m289[vdseff] @m289[id] @m290[vth] @m290[vgsteff] @m290[vdsat] @m290[vdseff] @m290[id] @m290[gm] @m290[gds] @m290[gmbs] @m291[vth] @m291[vgsteff] @m291[vdsat] @m291[vdseff] @m291[id] @m291[gm] @m291[gds] @m291[gmbs] @m292[vth] @m292[vgsteff] @m292[vdsat] @m292[vdseff] @m292[id] @m292[gm] @m292[gds] @m292[gmbs] @m293[vth] @m293[vgsteff] @m293[vdsat] @m293[vdseff] @m293[id] @m293[gm] @m293[gds] @m293[gmbs] @m294[vth] @m294[vgsteff] @m294[vdsat] @m294[vdseff] @m294[id] @m295[vth] @m295[vgsteff] @m295[vdsat] @m295[vdseff] @m295[id] @m295[gm] @m295[gds] @m295[gmbs] @m296[vth] @m296[vgsteff] @m296[vdsat] @m296[vdseff] @m296[id] @m296[gm] @m296[gds] @m296[gmbs] @m297[vth] @m297[vgsteff] @m297[vdsat] @m297[vdseff] @m297[id] @m297[gm] @m297[gds] @m297[gmbs] @m298[vth] @m298[vgsteff] @m298[vdsat] @m298[vdseff] @m298[id] @m298[gm] @m298[gds] @m298[gmbs] @m299[vth] @m299[vgsteff] @m299[vdsat] @m299[vdseff] @m299[id] @m300[vth] @m300[vgsteff] @m300[vdsat] @m300[vdseff] @m300[id] @m300[gm] @m300[gds] @m300[gmbs] @m301[vth] @m301[vgsteff] @m301[vdsat] @m301[vdseff] @m301[id] @m301[gm] @m301[gds] @m301[gmbs] @m302[vth] @m302[vgsteff] @m302[vdsat] @m302[vdseff] @m302[id] @m302[gm] @m302[gds] @m302[gmbs] @m303[vth] @m303[vgsteff] @m303[vdsat] @m303[vdseff] @m303[id] @m303[gm] @m303[gds] @m303[gmbs] @m304[vth] @m304[vgsteff] @m304[vdsat] @m304[vdseff] @m304[id] @m305[vth] @m305[vgsteff] @m305[vdsat] @m305[vdseff] @m305[id] @m305[gm] @m305[gds] @m305[gmbs] @m306[vth] @m306[vgsteff] @m306[vdsat] @m306[vdseff] @m306[id] @m306[gm] @m306[gds] @m306[gmbs] @m307[vth] @m307[vgsteff] @m307[vdsat] @m307[vdseff] @m307[id] @m307[gm] @m307[gds] @m307[gmbs] @m308[vth] @m308[vgsteff] @m308[vdsat] @m308[vdseff] @m308[id] @m308[gm] @m308[gds] @m308[gmbs] @m309[vth] @m309[vgsteff] @m309[vdsat] @m309[vdseff] @m309[id] @m310[vth] @m310[vgsteff] @m310[vdsat] @m310[vdseff] @m310[id] @m310[gm] @m310[gds] @m310[gmbs] @m311[vth] @m311[vgsteff] @m311[vdsat] @m311[vdseff] @m311[id] @m311[gm] @m311[gds] @m311[gmbs] @m312[vth] @m312[vgsteff] @m312[vdsat] @m312[vdseff] @m312[id] @m312[gm] @m312[gds] @m312[gmbs] @m313[vth] @m313[vgsteff] @m313[vdsat] @m313[vdseff] @m313[id] @m313[gm] @m313[gds] @m313[gmbs] @m314[vth] @m314[vgsteff] @m314[vdsat] @m314[vdseff] @m314[id] @m315[vth] @m315[vgsteff] @m315[vdsat] @m315[vdseff] @m315[id] @m315[gm] @m315[gds] @m315[gmbs] @m316[vth] @m316[vgsteff] @m316[vdsat] @m316[vdseff] @m316[id] @m316[gm] @m316[gds] @m316[gmbs] @m317[vth] @m317[vgsteff] @m317[vdsat] @m317[vdseff] @m317[id] @m317[gm] @m317[gds] @m317[gmbs] @m318[vth] @m318[vgsteff] @m318[vdsat] @m318[vdseff] @m318[id] @m318[gm] @m318[gds] @m318[gmbs] @m319[vth] @m319[vgsteff] @m319[vdsat] @m319[vdseff] @m319[id] @m320[vth] @m320[vgsteff] @m320[vdsat] @m320[vdseff] @m320[id] @m320[gm] @m320[gds] @m320[gmbs] @m321[vth] @m321[vgsteff] @m321[vdsat] @m321[vdseff] @m321[id] @m321[gm] @m321[gds] @m321[gmbs] @m322[vth] @m322[vgsteff] @m322[vdsat] @m322[vdseff] @m322[id] @m322[gm] @m322[gds] @m322[gmbs] @m323[vth] @m323[vgsteff] @m323[vdsat] @m323[vdseff] @m323[id] @m323[gm] @m323[gds] @m323[gmbs] @m324[vth] @m324[vgsteff] @m324[vdsat] @m324[vdseff] @m324[id] @m325[vth] @m325[vgsteff] @m325[vdsat] @m325[vdseff] @m325[id] @m325[gm] @m325[gds] @m325[gmbs] @m326[vth] @m326[vgsteff] @m326[vdsat] @m326[vdseff] @m326[id] @m326[gm] @m326[gds] @m326[gmbs] @m327[vth] @m327[vgsteff] @m327[vdsat] @m327[vdseff] @m327[id] @m327[gm] @m327[gds] @m327[gmbs] @m328[vth] @m328[vgsteff] @m328[vdsat] @m328[vdseff] @m328[id] @m328[gm] @m328[gds] @m328[gmbs] @m329[vth] @m329[vgsteff] @m329[vdsat] @m329[vdseff] @m329[id] @m330[vth] @m330[vgsteff] @m330[vdsat] @m330[vdseff] @m330[id] @m330[gm] @m330[gds] @m330[gmbs] @m331[vth] @m331[vgsteff] @m331[vdsat] @m331[vdseff] @m331[id] @m331[gm] @m331[gds] @m331[gmbs] @m332[vth] @m332[vgsteff] @m332[vdsat] @m332[vdseff] @m332[id] @m332[gm] @m332[gds] @m332[gmbs] @m333[vth] @m333[vgsteff] @m333[vdsat] @m333[vdseff] @m333[id] @m333[gm] @m333[gds] @m333[gmbs] @m334[vth] @m334[vgsteff] @m334[vdsat] @m334[vdseff] @m334[id] @m335[vth] @m335[vgsteff] @m335[vdsat] @m335[vdseff] @m335[id] @m335[gm] @m335[gds] @m335[gmbs] @m336[vth] @m336[vgsteff] @m336[vdsat] @m336[vdseff] @m336[id] @m336[gm] @m336[gds] @m336[gmbs] @m337[vth] @m337[vgsteff] @m337[vdsat] @m337[vdseff] @m337[id] @m337[gm] @m337[gds] @m337[gmbs] @m338[vth] @m338[vgsteff] @m338[vdsat] @m338[vdseff] @m338[id] @m338[gm] @m338[gds] @m338[gmbs] @m339[vth] @m339[vgsteff] @m339[vdsat] @m339[vdseff] @m339[id] @m340[vth] @m340[vgsteff] @m340[vdsat] @m340[vdseff] @m340[id] @m340[gm] @m340[gds] @m340[gmbs] @m341[vth] @m341[vgsteff] @m341[vdsat] @m341[vdseff] @m341[id] @m341[gm] @m341[gds] @m341[gmbs] @m342[vth] @m342[vgsteff] @m342[vdsat] @m342[vdseff] @m342[id] @m342[gm] @m342[gds] @m342[gmbs] @m343[vth] @m343[vgsteff] @m343[vdsat] @m343[vdseff] @m343[id] @m343[gm] @m343[gds] @m343[gmbs] @m344[vth] @m344[vgsteff] @m344[vdsat] @m344[vdseff] @m344[id] @m345[vth] @m345[vgsteff] @m345[vdsat] @m345[vdseff] @m345[id] @m345[gm] @m345[gds] @m345[gmbs] @m346[vth] @m346[vgsteff] @m346[vdsat] @m346[vdseff] @m346[id] @m346[gm] @m346[gds] @m346[gmbs] @m347[vth] @m347[vgsteff] @m347[vdsat] @m347[vdseff] @m347[id] @m347[gm] @m347[gds] @m347[gmbs] @m348[vth] @m348[vgsteff] @m348[vdsat] @m348[vdseff] @m348[id] @m348[gm] @m348[gds] @m348[gmbs] @m349[vth] @m349[vgsteff] @m349[vdsat] @m349[vdseff] @m349[id] @m350[vth] @m350[vgsteff] @m350[vdsat] @m350[vdseff] @m350[id] @m350[gm] @m350[gds] @m350[gmbs] @m351[vth] @m351[vgsteff] @m351[vdsat] @m351[vdseff] @m351[id] @m351[gm] @m351[gds] @m351[gmbs] @m352[vth] @m352[vgsteff] @m352[vdsat] @m352[vdseff] @m352[id] @m352[gm] @m352[gds] @m352[gmbs] @m353[vth] @m353[vgsteff] @m353[vdsat] @m353[vdseff] @m353[id] @m353[gm] @m353[gds] @m353[gmbs] @m354[vth] @m354[vgsteff] @m354[vdsat] @m354[vdseff] @m354[id] @m355[vth] @m355[vgsteff] @m355[vdsat] @m355[vdseff] @m355[id] @m355[gm] @m355[gds] @m355[gmbs] @m356[vth] @m356[vgsteff] @m356[vdsat] @m356[vdseff] @m356[id] @m356[gm] @m356[gds] @m356[gmbs] @m357[vth] @m357[vgsteff] @m357[vdsat] @m357[vdseff] @m357[id] @m357[gm] @m357[gds] @m357[gmbs] @m358[vth] @m358[vgsteff] @m358[vdsat] @m358[vdseff] @m358[id] @m358[gm] @m358[gds] @m358[gmbs] @m359[vth] @m359[vgsteff] @m359[vdsat] @m359[vdseff] @m359[id] @m360[vth] @m360[vgsteff] @m360[vdsat] @m360[vdseff] @m360[id] @m360[gm] @m360[gds] @m360[gmbs] @m361[vth] @m361[vgsteff] @m361[vdsat] @m361[vdseff] @m361[id] @m361[gm] @m361[gds] @m361[gmbs] @m362[vth] @m362[vgsteff] @m362[vdsat] @m362[vdseff] @m362[id] @m362[gm] @m362[gds] @m362[gmbs] @m363[vth] @m363[vgsteff] @m363[vdsat] @m363[vdseff] @m363[id] @m363[gm] @m363[gds] @m363[gmbs] @m364[vth] @m364[vgsteff] @m364[vdsat] @m364[vdseff] @m364[id] @m365[vth] @m365[vgsteff] @m365[vdsat] @m365[vdseff] @m365[id] @m365[gm] @m365[gds] @m365[gmbs] @m366[vth] @m366[vgsteff] @m366[vdsat] @m366[vdseff] @m366[id] @m366[gm] @m366[gds] @m366[gmbs] @m367[vth] @m367[vgsteff] @m367[vdsat] @m367[vdseff] @m367[id] @m367[gm] @m367[gds] @m367[gmbs] @m368[vth] @m368[vgsteff] @m368[vdsat] @m368[vdseff] @m368[id] @m368[gm] @m368[gds] @m368[gmbs] @m369[vth] @m369[vgsteff] @m369[vdsat] @m369[vdseff] @m369[id] @m370[vth] @m370[vgsteff] @m370[vdsat] @m370[vdseff] @m370[id] @m370[gm] @m370[gds] @m370[gmbs] @m371[vth] @m371[vgsteff] @m371[vdsat] @m371[vdseff] @m371[id] @m371[gm] @m371[gds] @m371[gmbs] @m372[vth] @m372[vgsteff] @m372[vdsat] @m372[vdseff] @m372[id] @m372[gm] @m372[gds] @m372[gmbs] @m373[vth] @m373[vgsteff] @m373[vdsat] @m373[vdseff] @m373[id] @m373[gm] @m373[gds] @m373[gmbs] @m374[vth] @m374[vgsteff] @m374[vdsat] @m374[vdseff] @m374[id] @m375[vth] @m375[vgsteff] @m375[vdsat] @m375[vdseff] @m375[id] @m375[gm] @m375[gds] @m375[gmbs] @m376[vth] @m376[vgsteff] @m376[vdsat] @m376[vdseff] @m376[id] @m376[gm] @m376[gds] @m376[gmbs] @m377[vth] @m377[vgsteff] @m377[vdsat] @m377[vdseff] @m377[id] @m377[gm] @m377[gds] @m377[gmbs] @m378[vth] @m378[vgsteff] @m378[vdsat] @m378[vdseff] @m378[id] @m378[gm] @m378[gds] @m378[gmbs] @m379[vth] @m379[vgsteff] @m379[vdsat] @m379[vdseff] @m379[id] @m380[vth] @m380[vgsteff] @m380[vdsat] @m380[vdseff] @m380[id] @m380[gm] @m380[gds] @m380[gmbs] @m381[vth] @m381[vgsteff] @m381[vdsat] @m381[vdseff] @m381[id] @m381[gm] @m381[gds] @m381[gmbs] @m382[vth] @m382[vgsteff] @m382[vdsat] @m382[vdseff] @m382[id] @m382[gm] @m382[gds] @m382[gmbs] @m383[vth] @m383[vgsteff] @m383[vdsat] @m383[vdseff] @m383[id] @m383[gm] @m383[gds] @m383[gmbs] @m384[vth] @m384[vgsteff] @m384[vdsat] @m384[vdseff] @m384[id] @m385[vth] @m385[vgsteff] @m385[vdsat] @m385[vdseff] @m385[id] @m385[gm] @m385[gds] @m385[gmbs] @m386[vth] @m386[vgsteff] @m386[vdsat] @m386[vdseff] @m386[id] @m386[gm] @m386[gds] @m386[gmbs] @m387[vth] @m387[vgsteff] @m387[vdsat] @m387[vdseff] @m387[id] @m387[gm] @m387[gds] @m387[gmbs] @m388[vth] @m388[vgsteff] @m388[vdsat] @m388[vdseff] @m388[id] @m388[gm] @m388[gds] @m388[gmbs] @m389[vth] @m389[vgsteff] @m389[vdsat] @m389[vdseff] @m389[id] @m390[vth] @m390[vgsteff] @m390[vdsat] @m390[vdseff] @m390[id] @m390[gm] @m390[gds] @m390[gmbs] @m391[vth] @m391[vgsteff] @m391[vdsat] @m391[vdseff] @m391[id] @m391[gm] @m391[gds] @m391[gmbs] @m392[vth] @m392[vgsteff] @m392[vdsat] @m392[vdseff] @m392[id] @m392[gm] @m392[gds] @m392[gmbs] @m393[vth] @m393[vgsteff] @m393[vdsat] @m393[vdseff] @m393[id] @m393[gm] @m393[gds] @m393[gmbs] @m394[vth] @m394[vgsteff] @m394[vdsat] @m394[vdseff] @m394[id] @m395[vth] @m395[vgsteff] @m395[vdsat] @m395[vdseff] @m395[id] @m395[gm] @m395[gds] @m395[gmbs] @m396[vth] @m396[vgsteff] @m396[vdsat] @m396[vdseff] @m396[id] @m396[gm] @m396[gds] @m396[gmbs] @m397[vth] @m397[vgsteff] @m397[vdsat] @m397[vdseff] @m397[id] @m397[gm] @m397[gds] @m397[gmbs] @m398[vth] @m398[vgsteff] @m398[vdsat] @m398[vdseff] @m398[id] @m398[gm] @m398[gds] @m398[gmbs] @m399[vth] @m399[vgsteff] @m399[vdsat] @m399[vdseff] @m399[id] @m400[vth] @m400[vgsteff] @m400[vdsat] @m400[vdseff] @m400[id] @m400[gm] @m400[gds] @m400[gmbs] @m401[vth] @m401[vgsteff] @m401[vdsat] @m401[vdseff] @m401[id] @m401[gm] @m401[gds] @m401[gmbs] @m402[vth] @m402[vgsteff] @m402[vdsat] @m402[vdseff] @m402[id] @m402[gm] @m402[gds] @m402[gmbs] @m403[vth] @m403[vgsteff] @m403[vdsat] @m403[vdseff] @m403[id] @m403[gm] @m403[gds] @m403[gmbs] @m404[vth] @m404[vgsteff] @m404[vdsat] @m404[vdseff] @m404[id] @m405[vth] @m405[vgsteff] @m405[vdsat] @m405[vdseff] @m405[id] @m405[gm] @m405[gds] @m405[gmbs] @m406[vth] @m406[vgsteff] @m406[vdsat] @m406[vdseff] @m406[id] @m406[gm] @m406[gds] @m406[gmbs] @m407[vth] @m407[vgsteff] @m407[vdsat] @m407[vdseff] @m407[id] @m407[gm] @m407[gds] @m407[gmbs] @m408[vth] @m408[vgsteff] @m408[vdsat] @m408[vdseff] @m408[id] @m408[gm] @m408[gds] @m408[gmbs] @m409[vth] @m409[vgsteff] @m409[vdsat] @m409[vdseff] @m409[id] @m410[vth] @m410[vgsteff] @m410[vdsat] @m410[vdseff] @m410[id] @m410[gm] @m410[gds] @m410[gmbs] @m411[vth] @m411[vgsteff] @m411[vdsat] @m411[vdseff] @m411[id] @m411[gm] @m411[gds] @m411[gmbs] @m412[vth] @m412[vgsteff] @m412[vdsat] @m412[vdseff] @m412[id] @m412[gm] @m412[gds] @m412[gmbs] @m413[vth] @m413[vgsteff] @m413[vdsat] @m413[vdseff] @m413[id] @m413[gm] @m413[gds] @m413[gmbs] @m414[vth] @m414[vgsteff] @m414[vdsat] @m414[vdseff] @m414[id] @m415[vth] @m415[vgsteff] @m415[vdsat] @m415[vdseff] @m415[id] @m415[gm] @m415[gds] @m415[gmbs] @m416[vth] @m416[vgsteff] @m416[vdsat] @m416[vdseff] @m416[id] @m416[gm] @m416[gds] @m416[gmbs] @m417[vth] @m417[vgsteff] @m417[vdsat] @m417[vdseff] @m417[id] @m417[gm] @m417[gds] @m417[gmbs] @m418[vth] @m418[vgsteff] @m418[vdsat] @m418[vdseff] @m418[id] @m418[gm] @m418[gds] @m418[gmbs] @m419[vth] @m419[vgsteff] @m419[vdsat] @m419[vdseff] @m419[id] @m420[vth] @m420[vgsteff] @m420[vdsat] @m420[vdseff] @m420[id] @m420[gm] @m420[gds] @m420[gmbs] @m421[vth] @m421[vgsteff] @m421[vdsat] @m421[vdseff] @m421[id] @m421[gm] @m421[gds] @m421[gmbs] @m422[vth] @m422[vgsteff] @m422[vdsat] @m422[vdseff] @m422[id] @m422[gm] @m422[gds] @m422[gmbs] @m423[vth] @m423[vgsteff] @m423[vdsat] @m423[vdseff] @m423[id] @m423[gm] @m423[gds] @m423[gmbs] @m424[vth] @m424[vgsteff] @m424[vdsat] @m424[vdseff] @m424[id] @m425[vth] @m425[vgsteff] @m425[vdsat] @m425[vdseff] @m425[id] @m425[gm] @m425[gds] @m425[gmbs] @m426[vth] @m426[vgsteff] @m426[vdsat] @m426[vdseff] @m426[id] @m426[gm] @m426[gds] @m426[gmbs] @m427[vth] @m427[vgsteff] @m427[vdsat] @m427[vdseff] @m427[id] @m427[gm] @m427[gds] @m427[gmbs] @m428[vth] @m428[vgsteff] @m428[vdsat] @m428[vdseff] @m428[id] @m428[gm] @m428[gds] @m428[gmbs] @m429[vth] @m429[vgsteff] @m429[vdsat] @m429[vdseff] @m429[id] @m430[vth] @m430[vgsteff] @m430[vdsat] @m430[vdseff] @m430[id] @m430[gm] @m430[gds] @m430[gmbs] @m431[vth] @m431[vgsteff] @m431[vdsat] @m431[vdseff] @m431[id] @m431[gm] @m431[gds] @m431[gmbs] @m432[vth] @m432[vgsteff] @m432[vdsat] @m432[vdseff] @m432[id] @m432[gm] @m432[gds] @m432[gmbs] @m433[vth] @m433[vgsteff] @m433[vdsat] @m433[vdseff] @m433[id] @m433[gm] @m433[gds] @m433[gmbs] @m434[vth] @m434[vgsteff] @m434[vdsat] @m434[vdseff] @m434[id] @m435[vth] @m435[vgsteff] @m435[vdsat] @m435[vdseff] @m435[id] @m435[gm] @m435[gds] @m435[gmbs] @m436[vth] @m436[vgsteff] @m436[vdsat] @m436[vdseff] @m436[id] @m436[gm] @m436[gds] @m436[gmbs] @m437[vth] @m437[vgsteff] @m437[vdsat] @m437[vdseff] @m437[id] @m437[gm] @m437[gds] @m437[gmbs] @m438[vth] @m438[vgsteff] @m438[vdsat] @m438[vdseff] @m438[id] @m438[gm] @m438[gds] @m438[gmbs] @m439[vth] @m439[vgsteff] @m439[vdsat] @m439[vdseff] @m439[id] @m440[vth] @m440[vgsteff] @m440[vdsat] @m440[vdseff] @m440[id] @m440[gm] @m440[gds] @m440[gmbs] @m441[vth] @m441[vgsteff] @m441[vdsat] @m441[vdseff] @m441[id] @m441[gm] @m441[gds] @m441[gmbs] @m442[vth] @m442[vgsteff] @m442[vdsat] @m442[vdseff] @m442[id] @m442[gm] @m442[gds] @m442[gmbs] @m443[vth] @m443[vgsteff] @m443[vdsat] @m443[vdseff] @m443[id] @m443[gm] @m443[gds] @m443[gmbs] @m444[vth] @m444[vgsteff] @m444[vdsat] @m444[vdseff] @m444[id] @m445[vth] @m445[vgsteff] @m445[vdsat] @m445[vdseff] @m445[id] @m445[gm] @m445[gds] @m445[gmbs] @m446[vth] @m446[vgsteff] @m446[vdsat] @m446[vdseff] @m446[id] @m446[gm] @m446[gds] @m446[gmbs] @m447[vth] @m447[vgsteff] @m447[vdsat] @m447[vdseff] @m447[id] @m447[gm] @m447[gds] @m447[gmbs] @m448[vth] @m448[vgsteff] @m448[vdsat] @m448[vdseff] @m448[id] @m448[gm] @m448[gds] @m448[gmbs] @m449[vth] @m449[vgsteff] @m449[vdsat] @m449[vdseff] @m449[id] @m450[vth] @m450[vgsteff] @m450[vdsat] @m450[vdseff] @m450[id] @m450[gm] @m450[gds] @m450[gmbs] @m451[vth] @m451[vgsteff] @m451[vdsat] @m451[vdseff] @m451[id] @m451[gm] @m451[gds] @m451[gmbs] @m452[vth] @m452[vgsteff] @m452[vdsat] @m452[vdseff] @m452[id] @m452[gm] @m452[gds] @m452[gmbs] @m453[vth] @m453[vgsteff] @m453[vdsat] @m453[vdseff] @m453[id] @m453[gm] @m453[gds] @m453[gmbs] @m454[vth] @m454[vgsteff] @m454[vdsat] @m454[vdseff] @m454[id] @m454[gm] @m454[gds] @m454[gmbs] @m455[vth] @m455[vgsteff] @m455[vdsat] @m455[vdseff] @m455[id] @m455[gm] @m455[gds] @m455[gmbs] @m456[vth] @m456[vgsteff] @m456[vdsat] @m456[vdseff] @m456[id] @m456[gm] @m456[gds] @m456[gmbs] @m457[vth] @m457[vgsteff] @m457[vdsat] @m457[vdseff] @m457[id] @m457[gm] @m457[gds] @m457[gmbs] @m458[vth] @m458[vgsteff] @m458[vdsat] @m458[vdseff] @m458[id] @m458[gm] @m458[gds] @m458[gmbs] @m459[vth] @m459[vgsteff] @m459[vdsat] @m459[vdseff] @m459[id] @m459[gm] @m459[gds] @m459[gmbs] @m460[vth] @m460[vgsteff] @m460[vdsat] @m460[vdseff] @m460[id] @m460[gm] @m460[gds] @m460[gmbs] @m461[vth] @m461[vgsteff] @m461[vdsat] @m461[vdseff] @m461[id] @m461[gm] @m461[gds] @m461[gmbs] @m462[vth] @m462[vgsteff] @m462[vdsat] @m462[vdseff] @m462[id] @m462[gm] @m462[gds] @m462[gmbs] @m463[vth] @m463[vgsteff] @m463[vdsat] @m463[vdseff] @m463[id] @m463[gm] @m463[gds] @m463[gmbs] @m464[vth] @m464[vgsteff] @m464[vdsat] @m464[vdseff] @m464[id] @m465[vth] @m465[vgsteff] @m465[vdsat] @m465[vdseff] @m465[id] @m465[gm] @m465[gds] @m465[gmbs] @m466[vth] @m466[vgsteff] @m466[vdsat] @m466[vdseff] @m466[id] @m466[gm] @m466[gds] @m466[gmbs] @m467[vth] @m467[vgsteff] @m467[vdsat] @m467[vdseff] @m467[id] @m467[gm] @m467[gds] @m467[gmbs] @m468[vth] @m468[vgsteff] @m468[vdsat] @m468[vdseff] @m468[id] @m468[gm] @m468[gds] @m468[gmbs] @m469[vth] @m469[vgsteff] @m469[vdsat] @m469[vdseff] @m469[id] @m470[vth] @m470[vgsteff] @m470[vdsat] @m470[vdseff] @m470[id] @m470[gm] @m470[gds] @m470[gmbs]
