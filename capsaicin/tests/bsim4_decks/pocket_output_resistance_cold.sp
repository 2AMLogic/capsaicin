* BSIM4.5.0 pocket-implant factor of the channel-length-modulation output conductance
* (5.7.6): `fprout`. The oracle multiplies the CLM coefficient of (5.7.5) by
* `1 / (1 + fprout sqrt(Leff) / (Vgsteff + 2 Vt))`, with `Leff` in metres and `Vt` the thermal
* voltage at the temperature of evaluation; `docs/bsim4.md` records the probes. `Vdsat` and
* `Vdseff` do not move. At three gate biases and near threshold, at two lengths, in the linear
* and the saturated region, with the gate-dependent series resistance, with `pvag`, with the
* length, width and product terms of `fprout`, at reverse body bias, on fingers, at a narrow
* width and on a p-channel card with mirrored biases. The current and all three conductances
* are held. A negative `fprout` is fatal in the oracle and is refused here.
* The same instances at -40 C: the thermal voltage of the factor follows the temperature.
.model plain nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7
.model factor nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 fprout=1e5
.model weak nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 fprout=1e4
.model gate nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 rdsw=200 prwg=0.5 fprout=1e5
.model pvag nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=8e4 rdsw=200 pvag=3 fprout=1e5
.model geom nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 fprout=1e5 lfprout=2e5 wfprout=1e6 pfprout=1e6
.model p_factor pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=-0.3 pclm=0.5 vsat=2e7 fprout=1e5
m0 d0 g0  0 0 plain w=10u l=1u
vd0 d0 0 3.0
vg0 g0 0 1.5
m1 d1 g1  0 0 factor w=10u l=1u
vd1 d1 0 3.0
vg1 g1 0 1.5
m2 d2 g2  0 0 factor w=10u l=1u
vd2 d2 0 3.0
vg2 g2 0 0.6
m3 d3 g3  0 0 weak w=10u l=1u
vd3 d3 0 3.0
vg3 g3 0 2.5
m4 d4 g4  0 0 factor w=10u l=0.15u
vd4 d4 0 1.2
vg4 g4 0 1.0
m5 d5 g5  0 0 factor w=10u l=10u
vd5 d5 0 3.0
vg5 g5 0 1.5
m6 d6 g6  0 0 factor w=10u l=1u
vd6 d6 0 0.1
vg6 g6 0 0.8
m7 d7 g7  0 0 gate w=10u l=1u
vd7 d7 0 3.0
vg7 g7 0 1.5
m8 d8 g8  0 0 pvag w=10u l=1u
vd8 d8 0 1.2
vg8 g8 0 1.0
m9 d9 g9  0 0 geom w=10u l=1u
vd9 d9 0 3.0
vg9 g9 0 1.5
m10 d10 g10  0 0 p_factor w=10u l=1u
vd10 d10 0 -3.0
vg10 g10 0 -1.5
m11 d11 g11  0 0 factor w=40u l=1u nf=4
vd11 d11 0 3.0
vg11 g11 0 1.5
m12 d12 g12  0 0 factor w=1u l=1u
vd12 d12 0 3.0
vg12 g12 0 1.5
m13 d13 g13  b13 0 factor w=10u l=1u
vb13 b13 0 -1.5
vd13 d13 0 3.0
vg13 g13 0 1.5
m14 d14 g14  0 0 factor w=10u l=1u
vd14 d14 0 3.0
vg14 g14 0 0.4
m15 d15 g15  0 0 factor w=10u l=1u
vd15 d15 0 3.0
vg15 g15 0 0.25
.temp -40
.op
* observe: @m0[vth] @m0[vgsteff] @m0[vdsat] @m0[vdseff] @m0[id] @m0[gm] @m0[gds] @m0[gmbs] @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs]
.end
