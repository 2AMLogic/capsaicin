* BSIM4.5 negative prwg at identical terminal biases. Only the model setup differs.
* m1 and m2 share a model across two sizes. cz is declared before cz1.
* m5 has the same card and geometry as m1 and m3 under a distinct model name.
* reltol: 2e-4
.temp 27
vd d 0 0.5
vg g 0 1.5
.model shared nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=-0.26 paramchk=1
.model cz nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=-0.26 paramchk=1
.model cz1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=-0.26 paramchk=1
.model control nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdswmin=0 rsh=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 vsat=8e4 rdsw=200 prwg=-0.26 paramchk=1
m1 d g 0 0 shared w=10u l=1u
m2 d g 0 0 shared w=1u l=0.15u
m3 d g 0 0 cz w=10u l=1u
m4 d g 0 0 cz1 w=10u l=1u
m5 d g 0 0 control w=10u l=1u
* observe: @m1[id] @m1[vdsat] @m2[id] @m2[vdsat] @m3[id] @m3[vdsat] @m4[id] @m4[vdsat] @m5[id] @m5[vdsat]
.op
