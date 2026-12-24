* BSIM4 mobMod = 3, the high-k mobility model of the 4.6 line ((5.13) of the 4.6 manual), as the oracle computes
* it, at the nominal temperature: the degradation is (ua + uc Vbseff) Eeff^eu with
* Eeff = (Vgsteff + C0 (VTH0 - VFB - Phi_s)) / (6 Toxe) counted in MV/cm, C0 = 2 for NMOS and 2.5 for PMOS; the
* flat-band term is the one of mobMod = 2 and of the charge thickness, floored at zero, with VFB written or
* following VTH0, and VTH0 and VFB moved together by delvto. So each `hk_` card prints, to the oracle's digits,
* the `uv_` card beside it: the same card at mobMod = 2, whose field is the same over Toxe in V/m, with ua, uc,
* ua1 and uc1 times (1e-8 / 6)^eu. `ub`, `ub1` and a nonzero `ud` do not enter this record; the `ud` term is
* held at tnom (../mobility_high_k_ud.sp). An omitted ua takes 1e-9, uc -4.65e-11 and ud 0 on the 4.6 line, and eu
* 1.67 on an NMOS card and 1.0 on a PMOS one; a negative eu is reset to 0 by the oracle's parameter check and
* refused. `dflt` omits ua, uc and ud: at tnom it is the `base` card. The length term of the exponent at
* Leff = 1 um (`leu`) is the written exponent of `eu3`. `ucn` and `ucp` write uc of both signs at reverse body
* biases; `vfbg`, `vfbh`, `clm0`, `clm3` and `thin` write vfb; `dltc` is `vfbh` under delvto = 0.1 V; `lua`
* writes the geometry terms of ua at two sizes, beside `luac` and `luac2`, which write their sums; `chk` is a
* checked card; `res` and `ext` the internal and the external resistance; `neg` a ua below the limit of the
* mobility denominator; `all` several effects at once with ub and ub1 written. The `p` cards are p-channel ones
* at the mirrored biases, `pdlt` under delvto = -0.1 V beside `pdtc`. The instance parameters nf and m are on
* `base`, which also runs in subthreshold and in reverse operation.
.model hk_base nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 
.model uv_base nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=2.1902183430891198e-24 uc=-1.0184515295364406e-25 ud=0 ub=0 ua1=0 ub1=0 uc1=0 
.model hk_dflt nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 
.model hk_eu1 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 
.model uv_eu1 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1.6666666666666669e-18 uc=-7.750000000000001e-20 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 
.model hk_eu0 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=0 
.model uv_eu0 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=0 
.model hk_eu25 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=2.5 
.model uv_eu25 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1.1340230290662864e-31 uc=-5.273207085158231e-33 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=2.5 
.model hk_eu3 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=3 
.model uv_eu3 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=4.62962962962963e-36 uc=-2.152777777777778e-37 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=3 
.model hk_leu nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-9 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 leu=2
.model hk_ucn nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-1e-10 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 
.model uv_ucn nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1.6666666666666669e-18 uc=-1.6666666666666667e-19 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 
.model hk_ucp nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=1e-10 ud=0 ub=0 ua1=0 ub1=0 uc1=0 
.model uv_ucp nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=2.1902183430891198e-24 uc=2.1902183430891197e-25 ud=0 ub=0 ua1=0 ub1=0 uc1=0 
.model hk_vfbg nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=-1.2
.model uv_vfbg nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1.6666666666666669e-18 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=-1.2
.model hk_vfbh nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=-1.0
.model uv_vfbh nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1.6666666666666669e-18 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=-1.0
.model hk_dltc nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.4 mobmod=3 ua=1e-09 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=-0.9
.model uv_dltc nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.4 mobmod=2 ua=1.6666666666666669e-18 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=-0.9
.model hk_clm0 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=0
.model uv_clm0 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1.6666666666666669e-18 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=0
.model hk_clm3 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=-0.3
.model uv_clm3 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1.6666666666666669e-18 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=-0.3
.model hk_chk nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 paramchk=1
.model uv_chk nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=2.1902183430891198e-24 uc=-1.0184515295364406e-25 ud=0 ub=0 ua1=0 ub1=0 uc1=0 paramchk=1
.model hk_res nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-1e-10 ud=0 ub=0 ua1=0 ub1=0 uc1=0 rdsw=200 prwg=0.5
.model uv_res nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=2.1902183430891198e-24 uc=-2.1902183430891197e-25 ud=0 ub=0 ua1=0 ub1=0 uc1=0 rdsw=200 prwg=0.5
.model hk_ext nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-1e-10 ud=0 ub=0 ua1=0 ub1=0 uc1=0 rdsmod=1
.model uv_ext nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=2.1902183430891198e-24 uc=-2.1902183430891197e-25 ud=0 ub=0 ua1=0 ub1=0 uc1=0 rdsmod=1
.model hk_neg nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=-1.2 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 
.model uv_neg nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=-2e-09 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 
.model hk_lua nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 lua=-1.5e-10 wua=2.5e-8 pua=5e-9
.model uv_lua nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1.6666666666666669e-18 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 lua=-2.5e-19 wua=4.1666666666666664e-17 pua=8.333333333333334e-18
.model hk_luac nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=3.35e-9 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1
.model hk_luac2 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=2.45e-9 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1
.model hk_thin nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 toxe=2e-9 toxm=2e-9 toxp=2e-9
.model uv_thin nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1.6666666666666669e-18 uc=-7.750000000000001e-20 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 toxe=2e-9 toxm=2e-9 toxp=2e-9
.model hk_all nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-1e-10 ud=0 ub=1e-19 ua1=0 ub1=-1e-15 uc1=0 eu=1 a0=0.5 ags=0.2 keta=0.04
.model uv_all nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=2 ua=1.6666666666666669e-18 uc=-1.6666666666666667e-19 ud=0 ub=1e-19 ua1=0 ub1=-1e-15 uc1=0 eu=1 a0=0.5 ags=0.2 keta=0.04
.model hk_pbase pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 
.model uv_pbase pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 mobmod=2 ua=1.6666666666666669e-18 uc=-7.750000000000001e-20 ud=0 ub=0 ua1=0 ub1=0 uc1=0 
.model hk_peu pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1.67 
.model uv_peu pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 mobmod=2 ua=2.1902183430891198e-24 uc=-1.0184515295364406e-25 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1.67 
.model hk_pvfb pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 mobmod=3 ua=1e-09 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=1.2
.model uv_pvfb pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 mobmod=2 ua=1.6666666666666669e-18 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=1.2
.model hk_pdlt pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 mobmod=3 ua=1e-09 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=1.0
.model uv_pdlt pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 mobmod=2 ua=1.6666666666666669e-18 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=1.0
.model hk_pdtc pmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.4 mobmod=3 ua=1e-9 uc=0 ud=0 ub=0 ua1=0 ub1=0 uc1=0 eu=1 vfb=0.9
m1 d1 g1 0 b1 hk_base w=10u l=1u
m2 d2 g2 0 b2 hk_base w=10u l=1u
m3 d3 g3 0 b3 hk_base w=10u l=1u
m4 d4 g4 0 b4 hk_base w=10u l=1u
m5 d5 g5 0 b5 hk_base w=10u l=1u
m6 d6 g6 0 b6 hk_base w=10u l=1u
m7 d7 g7 0 b7 hk_base w=10u l=1u
m8 d8 g8 0 b8 hk_base w=10u l=1u
m9 d9 g9 0 b9 uv_base w=10u l=1u
m10 d10 g10 0 b10 uv_base w=10u l=1u
m11 d11 g11 0 b11 uv_base w=10u l=1u
m12 d12 g12 0 b12 uv_base w=10u l=1u
m13 d13 g13 0 b13 uv_base w=10u l=1u
m14 d14 g14 0 b14 uv_base w=10u l=1u
m15 d15 g15 0 b15 uv_base w=10u l=1u
m16 d16 g16 0 b16 uv_base w=10u l=1u
m17 d17 g17 0 b17 hk_base w=10u l=1u nf=4
m18 d18 g18 0 b18 uv_base w=10u l=1u nf=4
m19 d19 g19 0 b19 hk_base w=10u l=1u m=3
m20 d20 g20 0 b20 uv_base w=10u l=1u m=3
m21 d21 g21 0 b21 hk_dflt w=10u l=1u
m22 d22 g22 0 b22 hk_dflt w=10u l=1u
m23 d23 g23 0 b23 hk_eu1 w=10u l=1u
m24 d24 g24 0 b24 hk_eu1 w=10u l=1u
m25 d25 g25 0 b25 uv_eu1 w=10u l=1u
m26 d26 g26 0 b26 uv_eu1 w=10u l=1u
m27 d27 g27 0 b27 hk_eu0 w=10u l=1u
m28 d28 g28 0 b28 uv_eu0 w=10u l=1u
m29 d29 g29 0 b29 hk_eu25 w=10u l=1u
m30 d30 g30 0 b30 hk_eu25 w=10u l=1u
m31 d31 g31 0 b31 uv_eu25 w=10u l=1u
m32 d32 g32 0 b32 uv_eu25 w=10u l=1u
m33 d33 g33 0 b33 hk_eu3 w=10u l=1u
m34 d34 g34 0 b34 uv_eu3 w=10u l=1u
m35 d35 g35 0 b35 hk_leu w=10u l=1u
m36 d36 g36 0 b36 hk_ucn w=10u l=1u
m37 d37 g37 0 b37 hk_ucn w=10u l=1u
m38 d38 g38 0 b38 uv_ucn w=10u l=1u
m39 d39 g39 0 b39 uv_ucn w=10u l=1u
m40 d40 g40 0 b40 hk_ucp w=10u l=1u
m41 d41 g41 0 b41 hk_ucp w=10u l=1u
m42 d42 g42 0 b42 uv_ucp w=10u l=1u
m43 d43 g43 0 b43 uv_ucp w=10u l=1u
m44 d44 g44 0 b44 hk_vfbg w=10u l=1u
m45 d45 g45 0 b45 hk_vfbg w=10u l=1u
m46 d46 g46 0 b46 uv_vfbg w=10u l=1u
m47 d47 g47 0 b47 uv_vfbg w=10u l=1u
m48 d48 g48 0 b48 hk_vfbh w=10u l=1u
m49 d49 g49 0 b49 hk_vfbh w=10u l=1u
m50 d50 g50 0 b50 uv_vfbh w=10u l=1u
m51 d51 g51 0 b51 uv_vfbh w=10u l=1u
m52 d52 g52 0 b52 hk_vfbh w=10u l=1u delvto=0.1
m53 d53 g53 0 b53 hk_vfbh w=10u l=1u delvto=0.1
m54 d54 g54 0 b54 uv_vfbh w=10u l=1u delvto=0.1
m55 d55 g55 0 b55 uv_vfbh w=10u l=1u delvto=0.1
m56 d56 g56 0 b56 hk_dltc w=10u l=1u
m57 d57 g57 0 b57 hk_dltc w=10u l=1u
m58 d58 g58 0 b58 uv_dltc w=10u l=1u
m59 d59 g59 0 b59 uv_dltc w=10u l=1u
m60 d60 g60 0 b60 hk_clm0 w=10u l=1u
m61 d61 g61 0 b61 uv_clm0 w=10u l=1u
m62 d62 g62 0 b62 hk_clm3 w=10u l=1u
m63 d63 g63 0 b63 uv_clm3 w=10u l=1u
m64 d64 g64 0 b64 hk_chk w=10u l=1u
m65 d65 g65 0 b65 hk_chk w=10u l=1u
m66 d66 g66 0 b66 uv_chk w=10u l=1u
m67 d67 g67 0 b67 uv_chk w=10u l=1u
m68 d68 g68 0 b68 hk_res w=10u l=1u
m69 d69 g69 0 b69 uv_res w=10u l=1u
m70 d70 g70 0 b70 hk_ext w=10u l=1u
m71 d71 g71 0 b71 uv_ext w=10u l=1u
m72 d72 g72 0 b72 hk_neg w=10u l=1u
m73 d73 g73 0 b73 uv_neg w=10u l=1u
m74 d74 g74 0 b74 hk_lua w=10u l=1u
m75 d75 g75 0 b75 uv_lua w=10u l=1u
m76 d76 g76 0 b76 hk_lua w=20u l=0.5u
m77 d77 g77 0 b77 uv_lua w=20u l=0.5u
m78 d78 g78 0 b78 hk_luac w=10u l=1u
m79 d79 g79 0 b79 hk_luac2 w=20u l=0.5u
m80 d80 g80 0 b80 hk_thin w=10u l=1u
m81 d81 g81 0 b81 hk_thin w=10u l=1u
m82 d82 g82 0 b82 uv_thin w=10u l=1u
m83 d83 g83 0 b83 uv_thin w=10u l=1u
m84 d84 g84 0 b84 hk_all w=10u l=1u
m85 d85 g85 0 b85 hk_all w=10u l=1u
m86 d86 g86 0 b86 uv_all w=10u l=1u
m87 d87 g87 0 b87 uv_all w=10u l=1u
m88 d88 g88 0 b88 hk_pbase w=10u l=1u
m89 d89 g89 0 b89 hk_pbase w=10u l=1u
m90 d90 g90 0 b90 hk_pbase w=10u l=1u
m91 d91 g91 0 b91 hk_pbase w=10u l=1u
m92 d92 g92 0 b92 hk_pbase w=10u l=1u
m93 d93 g93 0 b93 uv_pbase w=10u l=1u
m94 d94 g94 0 b94 uv_pbase w=10u l=1u
m95 d95 g95 0 b95 uv_pbase w=10u l=1u
m96 d96 g96 0 b96 uv_pbase w=10u l=1u
m97 d97 g97 0 b97 uv_pbase w=10u l=1u
m98 d98 g98 0 b98 hk_peu w=10u l=1u
m99 d99 g99 0 b99 hk_peu w=10u l=1u
m100 d100 g100 0 b100 uv_peu w=10u l=1u
m101 d101 g101 0 b101 uv_peu w=10u l=1u
m102 d102 g102 0 b102 hk_pvfb w=10u l=1u
m103 d103 g103 0 b103 uv_pvfb w=10u l=1u
m104 d104 g104 0 b104 hk_pdlt w=10u l=1u delvto=-0.1
m105 d105 g105 0 b105 hk_pdlt w=10u l=1u delvto=-0.1
m106 d106 g106 0 b106 uv_pdlt w=10u l=1u delvto=-0.1
m107 d107 g107 0 b107 uv_pdlt w=10u l=1u delvto=-0.1
m108 d108 g108 0 b108 hk_pdtc w=10u l=1u
m109 d109 g109 0 b109 hk_pdtc w=10u l=1u
vd1 d1 0 0.05
vg1 g1 0 1.5
vb1 b1 0 0
vd2 d2 0 0.05
vg2 g2 0 1.5
vb2 b2 0 -1.5
vd3 d3 0 3
vg3 g3 0 1.5
vb3 b3 0 -1.5
vd4 d4 0 3
vg4 g4 0 0.8
vb4 b4 0 0
vd5 d5 0 0.05
vg5 g5 0 2.5
vb5 b5 0 -2.5
vd6 d6 0 1
vg6 g6 0 2
vb6 b6 0 -0.7
vd7 d7 0 0.05
vg7 g7 0 0.25
vb7 b7 0 0
vd8 d8 0 -0.05
vg8 g8 0 0.8
vb8 b8 0 -1
vd9 d9 0 0.05
vg9 g9 0 1.5
vb9 b9 0 0
vd10 d10 0 0.05
vg10 g10 0 1.5
vb10 b10 0 -1.5
vd11 d11 0 3
vg11 g11 0 1.5
vb11 b11 0 -1.5
vd12 d12 0 3
vg12 g12 0 0.8
vb12 b12 0 0
vd13 d13 0 0.05
vg13 g13 0 2.5
vb13 b13 0 -2.5
vd14 d14 0 1
vg14 g14 0 2
vb14 b14 0 -0.7
vd15 d15 0 0.05
vg15 g15 0 0.25
vb15 b15 0 0
vd16 d16 0 -0.05
vg16 g16 0 0.8
vb16 b16 0 -1
vd17 d17 0 0.05
vg17 g17 0 1.5
vb17 b17 0 0
vd18 d18 0 0.05
vg18 g18 0 1.5
vb18 b18 0 0
vd19 d19 0 0.05
vg19 g19 0 1.5
vb19 b19 0 0
vd20 d20 0 0.05
vg20 g20 0 1.5
vb20 b20 0 0
vd21 d21 0 0.05
vg21 g21 0 1.5
vb21 b21 0 0
vd22 d22 0 3
vg22 g22 0 1.5
vb22 b22 0 -1.5
vd23 d23 0 0.05
vg23 g23 0 1.5
vb23 b23 0 0
vd24 d24 0 3
vg24 g24 0 0.8
vb24 b24 0 0
vd25 d25 0 0.05
vg25 g25 0 1.5
vb25 b25 0 0
vd26 d26 0 3
vg26 g26 0 0.8
vb26 b26 0 0
vd27 d27 0 0.05
vg27 g27 0 1.5
vb27 b27 0 0
vd28 d28 0 0.05
vg28 g28 0 1.5
vb28 b28 0 0
vd29 d29 0 0.05
vg29 g29 0 1.5
vb29 b29 0 0
vd30 d30 0 3
vg30 g30 0 1.5
vb30 b30 0 -1.5
vd31 d31 0 0.05
vg31 g31 0 1.5
vb31 b31 0 0
vd32 d32 0 3
vg32 g32 0 1.5
vb32 b32 0 -1.5
vd33 d33 0 0.05
vg33 g33 0 1.5
vb33 b33 0 0
vd34 d34 0 0.05
vg34 g34 0 1.5
vb34 b34 0 0
vd35 d35 0 0.05
vg35 g35 0 1.5
vb35 b35 0 0
vd36 d36 0 0.05
vg36 g36 0 1.5
vb36 b36 0 -1.5
vd37 d37 0 3
vg37 g37 0 1.5
vb37 b37 0 -1.5
vd38 d38 0 0.05
vg38 g38 0 1.5
vb38 b38 0 -1.5
vd39 d39 0 3
vg39 g39 0 1.5
vb39 b39 0 -1.5
vd40 d40 0 0.05
vg40 g40 0 1.5
vb40 b40 0 -1.5
vd41 d41 0 0.05
vg41 g41 0 2.5
vb41 b41 0 -2.5
vd42 d42 0 0.05
vg42 g42 0 1.5
vb42 b42 0 -1.5
vd43 d43 0 0.05
vg43 g43 0 2.5
vb43 b43 0 -2.5
vd44 d44 0 0.05
vg44 g44 0 1.5
vb44 b44 0 0
vd45 d45 0 0.05
vg45 g45 0 0.8
vb45 b45 0 0
vd46 d46 0 0.05
vg46 g46 0 1.5
vb46 b46 0 0
vd47 d47 0 0.05
vg47 g47 0 0.8
vb47 b47 0 0
vd48 d48 0 0.05
vg48 g48 0 1.5
vb48 b48 0 0
vd49 d49 0 0.05
vg49 g49 0 0.8
vb49 b49 0 0
vd50 d50 0 0.05
vg50 g50 0 1.5
vb50 b50 0 0
vd51 d51 0 0.05
vg51 g51 0 0.8
vb51 b51 0 0
vd52 d52 0 0.05
vg52 g52 0 1.5
vb52 b52 0 0
vd53 d53 0 0.05
vg53 g53 0 0.8
vb53 b53 0 0
vd54 d54 0 0.05
vg54 g54 0 1.5
vb54 b54 0 0
vd55 d55 0 0.05
vg55 g55 0 0.8
vb55 b55 0 0
vd56 d56 0 0.05
vg56 g56 0 1.5
vb56 b56 0 0
vd57 d57 0 0.05
vg57 g57 0 0.8
vb57 b57 0 0
vd58 d58 0 0.05
vg58 g58 0 1.5
vb58 b58 0 0
vd59 d59 0 0.05
vg59 g59 0 0.8
vb59 b59 0 0
vd60 d60 0 0.05
vg60 g60 0 1.5
vb60 b60 0 0
vd61 d61 0 0.05
vg61 g61 0 1.5
vb61 b61 0 0
vd62 d62 0 0.05
vg62 g62 0 1.5
vb62 b62 0 0
vd63 d63 0 0.05
vg63 g63 0 1.5
vb63 b63 0 0
vd64 d64 0 0.05
vg64 g64 0 1.5
vb64 b64 0 0
vd65 d65 0 3
vg65 g65 0 1.5
vb65 b65 0 0
vd66 d66 0 0.05
vg66 g66 0 1.5
vb66 b66 0 0
vd67 d67 0 3
vg67 g67 0 1.5
vb67 b67 0 0
vd68 d68 0 0.5
vg68 g68 0 1.5
vb68 b68 0 0
vd69 d69 0 0.5
vg69 g69 0 1.5
vb69 b69 0 0
vd70 d70 0 3
vg70 g70 0 1.5
vb70 b70 0 0
vd71 d71 0 3
vg71 g71 0 1.5
vb71 b71 0 0
vd72 d72 0 0.05
vg72 g72 0 1.5
vb72 b72 0 0
vd73 d73 0 0.05
vg73 g73 0 1.5
vb73 b73 0 0
vd74 d74 0 0.05
vg74 g74 0 1.5
vb74 b74 0 0
vd75 d75 0 0.05
vg75 g75 0 1.5
vb75 b75 0 0
vd76 d76 0 0.05
vg76 g76 0 1.5
vb76 b76 0 0
vd77 d77 0 0.05
vg77 g77 0 1.5
vb77 b77 0 0
vd78 d78 0 0.05
vg78 g78 0 1.5
vb78 b78 0 0
vd79 d79 0 0.05
vg79 g79 0 1.5
vb79 b79 0 0
vd80 d80 0 0.05
vg80 g80 0 1.5
vb80 b80 0 0
vd81 d81 0 3
vg81 g81 0 0.8
vb81 b81 0 0
vd82 d82 0 0.05
vg82 g82 0 1.5
vb82 b82 0 0
vd83 d83 0 3
vg83 g83 0 0.8
vb83 b83 0 0
vd84 d84 0 3
vg84 g84 0 2.5
vb84 b84 0 -2.5
vd85 d85 0 0.05
vg85 g85 0 1.5
vb85 b85 0 -2.5
vd86 d86 0 3
vg86 g86 0 2.5
vb86 b86 0 -2.5
vd87 d87 0 0.05
vg87 g87 0 1.5
vb87 b87 0 -2.5
vd88 d88 0 -0.05
vg88 g88 0 -1.5
vb88 b88 0 -0
vd89 d89 0 -0.05
vg89 g89 0 -1.5
vb89 b89 0 1.5
vd90 d90 0 -3
vg90 g90 0 -1.5
vb90 b90 0 1.5
vd91 d91 0 -3
vg91 g91 0 -0.8
vb91 b91 0 -0
vd92 d92 0 -0.05
vg92 g92 0 -2.5
vb92 b92 0 2.5
vd93 d93 0 -0.05
vg93 g93 0 -1.5
vb93 b93 0 -0
vd94 d94 0 -0.05
vg94 g94 0 -1.5
vb94 b94 0 1.5
vd95 d95 0 -3
vg95 g95 0 -1.5
vb95 b95 0 1.5
vd96 d96 0 -3
vg96 g96 0 -0.8
vb96 b96 0 -0
vd97 d97 0 -0.05
vg97 g97 0 -2.5
vb97 b97 0 2.5
vd98 d98 0 -0.05
vg98 g98 0 -1.5
vb98 b98 0 -0
vd99 d99 0 -0.05
vg99 g99 0 -1.5
vb99 b99 0 1.5
vd100 d100 0 -0.05
vg100 g100 0 -1.5
vb100 b100 0 -0
vd101 d101 0 -0.05
vg101 g101 0 -1.5
vb101 b101 0 1.5
vd102 d102 0 -0.05
vg102 g102 0 -1.5
vb102 b102 0 -0
vd103 d103 0 -0.05
vg103 g103 0 -1.5
vb103 b103 0 -0
vd104 d104 0 -0.05
vg104 g104 0 -1.5
vb104 b104 0 -0
vd105 d105 0 -0.05
vg105 g105 0 -0.8
vb105 b105 0 -0
vd106 d106 0 -0.05
vg106 g106 0 -1.5
vb106 b106 0 -0
vd107 d107 0 -0.05
vg107 g107 0 -0.8
vb107 b107 0 -0
vd108 d108 0 -0.05
vg108 g108 0 -1.5
vb108 b108 0 0
vd109 d109 0 -0.05
vg109 g109 0 -0.8
vb109 b109 0 0
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[gm] @m38[gds] @m38[gmbs] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[gm] @m48[gds] @m48[gmbs] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[id] @m49[gm] @m49[gds] @m49[gmbs] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[id] @m50[gm] @m50[gds] @m50[gmbs] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[id] @m51[gm] @m51[gds] @m51[gmbs] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[id] @m52[gm] @m52[gds] @m52[gmbs] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[id] @m53[gm] @m53[gds] @m53[gmbs] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[id] @m54[gm] @m54[gds] @m54[gmbs] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[id] @m55[gm] @m55[gds] @m55[gmbs] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[id] @m56[gm] @m56[gds] @m56[gmbs] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[id] @m57[gm] @m57[gds] @m57[gmbs] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[id] @m58[gm] @m58[gds] @m58[gmbs] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[id] @m59[gm] @m59[gds] @m59[gmbs] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[id] @m60[gm] @m60[gds] @m60[gmbs] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[id] @m61[gm] @m61[gds] @m61[gmbs] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[id] @m62[gm] @m62[gds] @m62[gmbs] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[id] @m63[gm] @m63[gds] @m63[gmbs] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[id] @m64[gm] @m64[gds] @m64[gmbs] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[id] @m65[gm] @m65[gds] @m65[gmbs] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[id] @m66[gm] @m66[gds] @m66[gmbs] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[id] @m67[gm] @m67[gds] @m67[gmbs] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[id] @m68[gm] @m68[gds] @m68[gmbs] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[id] @m69[gm] @m69[gds] @m69[gmbs] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[id] @m70[gm] @m70[gds] @m70[gmbs] @m71[vth] @m71[vgsteff] @m71[vdsat] @m71[vdseff] @m71[id] @m71[gm] @m71[gds] @m71[gmbs] @m72[vth] @m72[vgsteff] @m72[vdsat] @m72[vdseff] @m72[id] @m72[gm] @m72[gds] @m72[gmbs] @m73[vth] @m73[vgsteff] @m73[vdsat] @m73[vdseff] @m73[id] @m73[gm] @m73[gds] @m73[gmbs] @m74[vth] @m74[vgsteff] @m74[vdsat] @m74[vdseff] @m74[id] @m74[gm] @m74[gds] @m74[gmbs] @m75[vth] @m75[vgsteff] @m75[vdsat] @m75[vdseff] @m75[id] @m75[gm] @m75[gds] @m75[gmbs] @m76[vth] @m76[vgsteff] @m76[vdsat] @m76[vdseff] @m76[id] @m76[gm] @m76[gds] @m76[gmbs] @m77[vth] @m77[vgsteff] @m77[vdsat] @m77[vdseff] @m77[id] @m77[gm] @m77[gds] @m77[gmbs] @m78[vth] @m78[vgsteff] @m78[vdsat] @m78[vdseff] @m78[id] @m78[gm] @m78[gds] @m78[gmbs] @m79[vth] @m79[vgsteff] @m79[vdsat] @m79[vdseff] @m79[id] @m79[gm] @m79[gds] @m79[gmbs] @m80[vth] @m80[vgsteff] @m80[vdsat] @m80[vdseff] @m80[id] @m80[gm] @m80[gds] @m80[gmbs] @m81[vth] @m81[vgsteff] @m81[vdsat] @m81[vdseff] @m81[id] @m81[gm] @m81[gds] @m81[gmbs] @m82[vth] @m82[vgsteff] @m82[vdsat] @m82[vdseff] @m82[id] @m82[gm] @m82[gds] @m82[gmbs] @m83[vth] @m83[vgsteff] @m83[vdsat] @m83[vdseff] @m83[id] @m83[gm] @m83[gds] @m83[gmbs] @m84[vth] @m84[vgsteff] @m84[vdsat] @m84[vdseff] @m84[id] @m84[gm] @m84[gds] @m84[gmbs] @m85[vth] @m85[vgsteff] @m85[vdsat] @m85[vdseff] @m85[id] @m85[gm] @m85[gds] @m85[gmbs] @m86[vth] @m86[vgsteff] @m86[vdsat] @m86[vdseff] @m86[id] @m86[gm] @m86[gds] @m86[gmbs] @m87[vth] @m87[vgsteff] @m87[vdsat] @m87[vdseff] @m87[id] @m87[gm] @m87[gds] @m87[gmbs] @m88[vth] @m88[vgsteff] @m88[vdsat] @m88[vdseff] @m88[id] @m88[gm] @m88[gds] @m88[gmbs] @m89[vth] @m89[vgsteff] @m89[vdsat] @m89[vdseff] @m89[id] @m89[gm] @m89[gds] @m89[gmbs] @m90[vth] @m90[vgsteff] @m90[vdsat] @m90[vdseff] @m90[id] @m90[gm] @m90[gds] @m90[gmbs] @m91[vth] @m91[vgsteff] @m91[vdsat] @m91[vdseff] @m91[id] @m91[gm] @m91[gds] @m91[gmbs] @m92[vth] @m92[vgsteff] @m92[vdsat] @m92[vdseff] @m92[id] @m92[gm] @m92[gds] @m92[gmbs] @m93[vth] @m93[vgsteff] @m93[vdsat] @m93[vdseff] @m93[id] @m93[gm] @m93[gds] @m93[gmbs] @m94[vth] @m94[vgsteff] @m94[vdsat] @m94[vdseff] @m94[id] @m94[gm] @m94[gds] @m94[gmbs] @m95[vth] @m95[vgsteff] @m95[vdsat] @m95[vdseff] @m95[id] @m95[gm] @m95[gds] @m95[gmbs] @m96[vth] @m96[vgsteff] @m96[vdsat] @m96[vdseff] @m96[id] @m96[gm] @m96[gds] @m96[gmbs] @m97[vth] @m97[vgsteff] @m97[vdsat] @m97[vdseff] @m97[id] @m97[gm] @m97[gds] @m97[gmbs] @m98[vth] @m98[vgsteff] @m98[vdsat] @m98[vdseff] @m98[id] @m98[gm] @m98[gds] @m98[gmbs] @m99[vth] @m99[vgsteff] @m99[vdsat] @m99[vdseff] @m99[id] @m99[gm] @m99[gds] @m99[gmbs] @m100[vth] @m100[vgsteff] @m100[vdsat] @m100[vdseff] @m100[id] @m100[gm] @m100[gds] @m100[gmbs] @m101[vth] @m101[vgsteff] @m101[vdsat] @m101[vdseff] @m101[id] @m101[gm] @m101[gds] @m101[gmbs] @m102[vth] @m102[vgsteff] @m102[vdsat] @m102[vdseff] @m102[id] @m102[gm] @m102[gds] @m102[gmbs] @m103[vth] @m103[vgsteff] @m103[vdsat] @m103[vdseff] @m103[id] @m103[gm] @m103[gds] @m103[gmbs] @m104[vth] @m104[vgsteff] @m104[vdsat] @m104[vdseff] @m104[id] @m104[gm] @m104[gds] @m104[gmbs] @m105[vth] @m105[vgsteff] @m105[vdsat] @m105[vdseff] @m105[id] @m105[gm] @m105[gds] @m105[gmbs] @m106[vth] @m106[vgsteff] @m106[vdsat] @m106[vdseff] @m106[id] @m106[gm] @m106[gds] @m106[gmbs] @m107[vth] @m107[vgsteff] @m107[vdsat] @m107[vdseff] @m107[id] @m107[gm] @m107[gds] @m107[gmbs] @m108[vth] @m108[vgsteff] @m108[vdsat] @m108[vdseff] @m108[id] @m108[gm] @m108[gds] @m108[gmbs] @m109[vth] @m109[vgsteff] @m109[vdsat] @m109[vdseff] @m109[id] @m109[gm] @m109[gds] @m109[gmbs]
