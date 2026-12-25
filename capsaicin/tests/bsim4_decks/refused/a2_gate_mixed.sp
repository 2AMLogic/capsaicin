* Loading an unused library must not confirm either geometry of the top-level shared cards.
* BSIM4.5 a2 above 1 at both sizes of one checked card (paramchk = 1), from la2 = 0.06 on a2 = 0.9 on
* the `kr110` card of a2_clm_limits.sp. The oracle's parameter check reaches the geometry set up last
* for a model: `shared` is set up at L = 0.15 um (m1), then at L = 0.20 um (m2), where it sets the
* scaled a2 of 1.2 to 1 and a1 to 0 while m1 keeps its 1.3; `reverse` is set up at L = 0.20 um (m5),
* then at L = 0.15 um (m6), which takes the clamp while m5 keeps 1.2. The unchecked card (paramchk = 0)
* keeps both values and is the control. Vds = 3 V, Vgs = 1.5 V, Vbs = 0.
* reltol: 2e-4
.lib "$CAPSAICIN_PDK_A2_GATE/a2_gate_library.lib" tt
.temp 27
vd d 0 3.0
vg g 0 1.5
.model shared nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1.3 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=1 rdsw=200 vsat=8e4 a2=0.9 la2=0.06
.model plain nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1.3 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 vsat=8e4 a2=0.9 la2=0.06
.model reverse nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1.3 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=1 rdsw=200 vsat=8e4 a2=0.9 la2=0.06
m1 d g 0 0 shared l=0.15u w=10u
m2 d g 0 0 shared l=0.20u w=10u
m3 d g 0 0 plain l=0.15u w=10u
m4 d g 0 0 plain l=0.20u w=10u
m5 d g 0 0 reverse l=0.20u w=10u
m6 d g 0 0 reverse l=0.15u w=10u
* observe: @m1[id] @m1[vdsat] @m2[id] @m2[vdsat] @m3[id] @m3[vdsat] @m4[id] @m4[vdsat] @m5[id] @m5[vdsat] @m6[id] @m6[vdsat]
.op
