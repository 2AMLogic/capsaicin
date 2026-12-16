* BSIM4.5.0 output conductance: channel-length modulation (5.7.5) and the DIBL
* output conductance (5.7.9), one term per card, at Vds = 3 V. The cards have no
* series resistance. SCBE, DITS, the long-channel CLM and the slope of the CLM
* current in deep saturation are not held yet (`docs/bsim4.md`).
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0
.model clm nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0 pclm=0.5
.model dibl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0 pdiblc1=0.39 pdiblc2=0.0086
.model diblb nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0 pdiblc1=0.39 pdiblc2=0.0086 pdiblcb=0.1 pvag=0.5
m1 d g 0 0 base w=10u l=1u
m2 d g 0 0 clm w=10u l=1u
m3 d g 0 0 clm w=10u l=0.15u
m5 d g 0 0 dibl w=10u l=1u
m6 d g 0 b diblb w=10u l=1u
vd d 0 3.0
vg g 0 1.5
vb b 0 -1.5
.op
* observe: @m1[id] @m2[id] @m2[gds] @m3[id] @m3[gds] @m5[id] @m5[gds] @m6[id] @m6[gds]
