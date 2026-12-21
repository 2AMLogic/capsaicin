* Small positive length-factor arguments in the BSIM4 threshold at reverse body bias.
* At L = 0.1 um the length term leaves dvt1w = 1 on m1 and 0.01 on m2.
* m3 isolates the longitudinal term. On m4 a small drain bias isolates DIBL.
* reltol: 2e-4
.model width nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=80 eta0=0 etab=0 dvt0=2.2 dvt0w=1e-13 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dvt1w=5.3e6 dvt2w=-0.032 ldvt1w=-529999.9
.model width_floor nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=80 eta0=0 etab=0 dvt0=2.2 dvt0w=1e-15 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 paramchk=1 dvt1w=5.3e6 dvt2w=-0.032 ldvt1w=-529999.999
.model length_floor nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=80 eta0=0 etab=0 dvt0=1e-15 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dvt1=1e-8 cdsc=0
.model dibl_floor nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=80 eta0=0 etab=0 dvt0=2.2 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dsub=1e-8
m1 d g 0 b width w=0.15u l=0.1u
m2 d g 0 b width_floor w=0.15u l=0.1u
m3 d g 0 b length_floor w=0.15u l=0.1u
m4 dd g 0 b dibl_floor w=0.15u l=0.1u
vd d 0 0.05
vdd dd 0 1e-11
vg g 0 1.5
vb b 0 -1
.op
* observe: @m1[vth] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth]
