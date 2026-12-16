* BSIM4.5.0 gate overdrive (3.1.6a) from strong inversion to 0.3 V below threshold:
* the swing n (3.2.3) and the offset voltage voff'.
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0
.model lowvf nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=1e-15 paramchk=0 voff=0.1 voffl=1e-8 nfactor=0.5 cdsc=1e-3
* voff is an offset of the subthreshold current: the gate sweep is shifted by it
m1 d g 0 0 base w=10u l=1u
m2 d2 g2 0 0 base w=10u l=1u
m3 d3 g3 0 0 lowvf w=10u l=1u
vd d 0 0.05
vd2 d2 0 0.05
vd3 d3 0 0.05
vg g 0 1.5
vg2 g2 0 0.25
vg3 g3 0 0.35
.op
* observe: @m1[vth] @m1[vgsteff] @m1[id] @m1[gm] @m2[vth] @m2[vgsteff] @m2[id] @m2[gm] @m3[vth] @m3[vgsteff] @m3[id] @m3[gm]
