* BSIM4.5.0 source/drain resistance (5.3.1, rdsmod 0): the current (5.4.5) and Vdsat (5.6.2)
* with Rds in the drain-current equation, at Vds = 0.5 V: rdsw, prwg, the width
* exponent wr, a narrow finger and the diffusion width. The channel-length
* modulation is off (pclm = 1e-6). rdswmin, prwb and the short-channel Vdsat with
* a resistance are not held yet (`docs/bsim4.md`).
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0
.model rds nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0 rdsw=200
.model prwg nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0 rdsw=200 prwg=0.5
.model wr nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0 rdsw=200 wr=0.5
.model wide nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0 rdsw=200 wint=1e-8 dwj=1e-8
m1 d g 0 0 base w=10u l=1u
m2 d g 0 0 rds w=10u l=1u
m4 d g 0 0 prwg w=10u l=1u
m6 d g 0 0 wr w=10u l=1u
m7 d g 0 0 rds w=1u l=1u
m8 d g 0 0 wide w=10u l=1u
vd d 0 0.5
vg g 0 1.5
.op
* observe: @m1[id] @m1[vdsat] @m1[vdseff] @m2[id] @m2[vdsat] @m2[vdseff] @m4[id] @m4[vdsat] @m6[id] @m7[id] @m7[vdsat] @m8[id] @m8[vdsat]
