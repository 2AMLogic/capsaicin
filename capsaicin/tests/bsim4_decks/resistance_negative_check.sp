* BSIM4.5.0 internal source/drain resistance (5.3.1, rdsmod 0) written negative on a checked card
* (paramchk = 1) whose model the deck sets up at two geometries. The oracle's parameter check runs
* once per model, at the geometry it sets up last: on `negative` it sets rdsw = -50 to zero on m2,
* the 1 um x 0.15 um device, and keeps it on m1, the 10 um x 1 um device, which prints the digits of
* the unchecked m3 on `plain`; m4 is the unchecked card at the checked size. At tnom the minimum that
* `prt` shifts on `shifted` is still positive, and m5 and m6 print their controls m7 and m8 on
* `control`; the _temperature and _cold copies take it below zero and above its written value.
* Vds = 3 V, Vgs = 1.5 V, Vbs = 0 V.
* reltol: 2e-4
.temp 27
.model negative nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-50 rdswmin=0 paramchk=1
.model plain nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-50 rdswmin=0 paramchk=0
.model shifted nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=0 rdswmin=50 prt=-200 paramchk=1
.model control nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=0 rdswmin=50 prt=-200 paramchk=0
m1 d1 g1 0 0 negative w=10u l=1u
m2 d2 g2 0 0 negative w=1u l=0.15u
m3 d1 g1 0 0 plain w=10u l=1u
m4 d2 g2 0 0 plain w=1u l=0.15u
m5 d1 g1 0 0 shifted w=10u l=1u
m6 d2 g2 0 0 shifted w=1u l=0.15u
m7 d1 g1 0 0 control w=10u l=1u
m8 d2 g2 0 0 control w=1u l=0.15u
vd1 d1 0 3
vd2 d2 0 3
vg1 g1 0 1.5
vg2 g2 0 1.5
.op
* observe: @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs]
