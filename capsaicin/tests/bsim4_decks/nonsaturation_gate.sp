* BSIM4 gate-dependent non-saturation coefficient (5.6.2e).
* For rise and fall, Abulk = 1, Rds = 0 and Esat Leff = 0.6 V.
* The gate biases cross the knees of both limits at Vgsteff = 0.5 V.
.model rise nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0 k2=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 a0=0 b0=0 keta=0 a1=1 a2=0.5 paramchk=0
.model fall nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0 k2=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 a0=0 b0=0 keta=0 a1=-1 a2=0.5 paramchk=0
.model fixed nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0 k2=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 a0=0 b0=0 keta=0 a1=0 a2=0.5 paramchk=0
.model unity nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0 k2=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 a0=0 b0=0 keta=0 a1=0.2 a2=1 paramchk=0
.model upper nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0 k2=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 a0=0 b0=0 keta=0 a1=-0.5 a2=1.1 paramchk=1
.model lower nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0 k2=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 a0=0 b0=0 keta=0 a1=0.5 a2=0.005 paramchk=1
.model unchecked nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0 k2=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 a0=0 b0=0 keta=0 a1=0.2 a2=1.1 paramchk=0
.model at_one nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0 k2=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 a0=0 b0=0 keta=0 a1=-0.5 a2=1 paramchk=1
* The pair on the five sky130 20 V n-channel cards, on a synthetic card
* with body effect, internal series resistance, CLM and impact ionisation.
.model r nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0.275 k2=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 a0=1 b0=0 keta=0 pclm=1.3 alpha0=1e-7 beta0=0.2 a1=0.37848 a2=0.54362
.model p pmos level=54 version=4.6 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0.275 k2=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 a0=1 b0=0 keta=0 pclm=1.3 a1=-0.2 a2=0.54362

vds d 0 1.5
vlin lin 0 0.05
vsub sub 0 0.2
vlow low 0 0.55
vleft left 0 0.78
vmid mid 0 0.8
vright right 0 0.82
vhigh high 0 1.5
vprobe probe 0 1.58
vbody body 0 -0.4
vpd pd 0 -1.5
vpg pg 0 -1.5
vpb pb 0 0.4

m1 d sub 0 0 rise l=0.15u w=10u
m2 d low 0 0 rise l=0.15u w=10u
m3 d left 0 0 rise l=0.15u w=10u
m4 d mid 0 0 rise l=0.15u w=10u
m5 d right 0 0 rise l=0.15u w=10u
m6 d high 0 0 rise l=0.15u w=10u
m7 lin mid 0 0 rise l=0.15u w=10u
m8 d sub 0 0 fall l=0.15u w=10u
m9 d low 0 0 fall l=0.15u w=10u
m10 d left 0 0 fall l=0.15u w=10u
m11 d mid 0 0 fall l=0.15u w=10u
m12 d right 0 0 fall l=0.15u w=10u
m13 d high 0 0 fall l=0.15u w=10u
m14 lin mid 0 0 fall l=0.15u w=10u
m15 d high 0 0 fixed l=0.15u w=10u
m16 d high 0 0 unity l=0.15u w=10u
m17 d high 0 0 upper l=0.15u w=10u
m18 d high 0 0 lower l=0.15u w=10u
m19 d high 0 0 unchecked l=0.15u w=10u
m20 d high 0 0 at_one l=0.15u w=10u
m21 lin high 0 body r l=0.15u w=10u
m22 d high 0 body r l=0.15u w=10u
m23 0 high lin body r l=0.15u w=10u
m24 pd pg 0 pb p l=0.15u w=10u
* Resolve the small body slopes in strong inversion.
m25 d probe 0 0 at_one l=0.15u w=10u
m26 d probe 0 0 rise l=0.15u w=10u
m27 d probe 0 0 unchecked l=0.15u w=10u
m28 d probe 0 0 fixed l=0.15u w=10u
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m1[isub] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m2[isub] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m3[isub] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m4[isub] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m5[isub] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m6[isub] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m7[isub] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m8[isub] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m9[isub] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m10[isub] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m11[isub] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m12[isub] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m13[isub] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m14[isub] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m15[isub] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m16[isub] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m17[isub] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m18[isub] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m19[isub] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m20[isub] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m21[isub] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m22[isub] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m23[isub] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m24[isub] @m25[gmbs] @m26[gmbs] @m27[gmbs] @m28[gmbs]
