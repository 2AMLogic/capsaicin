* BSIM4 electrical, physical and extraction oxide thicknesses (1.1 and 2.5.6).
.temp 125
* reltol: 2e-4
* Each odd instance omits a thickness and its even neighbour gives all three.
* m1 gives only toxp and m3 gives only dtox.
* An omitted toxm takes the initial toxe before toxp and dtox set the final toxe.
* With neither thickness given, dtox alone has no effect.
.model physical nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxp=4n
.model control_physical nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=4n toxp=4n toxm=3n
.model difference nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 dtox=0.5n
.model control_difference nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=3n toxp=3n toxm=3n
.model positive nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxp=4n dtox=0.5n
.model control_positive nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=4.5n toxp=4n toxm=3n
.model negative nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 dtox=-0.5n toxp=4n
.model control_negative nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=3.5n toxp=4n toxm=3n
.model extraction nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxp=4n toxm=5n
.model control_extraction nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=4n toxp=4n toxm=5n
.model large nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 dtox=4n toxm=4n
.model control_large nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=3n toxp=3n toxm=4n
.model electrical nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=4n dtox=0.5n
.model control_electrical nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=4n toxp=3.5n toxm=4n
.model both nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=4n toxp=3.5n dtox=1n
.model control_both nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=4n toxp=3.5n toxm=4n
.model base nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 toxp=4n toxm=4n
.model control_base nmos level=54 version=4.5 vth0=0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 toxe=4n toxp=4n toxm=4n
.model reverse nmos level=54 version=4.6 vth0=0.3 u0=0.04 k1=0.275 k2=-0.03 lpe0=0 k3=12 dvt0=2.2 eta0=0 dvt2=0 keta=0 toxp=2n dtox=0.5n
.model control_reverse nmos level=54 version=4.6 vth0=0.3 u0=0.04 k1=0.275 k2=-0.03 lpe0=0 k3=12 dvt0=2.2 eta0=0 dvt2=0 keta=0 toxe=2.5n toxp=2n toxm=3n
.model derived nmos level=54 version=4.6 vth0=0.3 u0=0.04 lpe0=0 k3=12 dvt0=2.2 eta0=0 dvt2=0 keta=0 toxp=3.5n dtox=-0.5n
.model control_derived nmos level=54 version=4.6 vth0=0.3 u0=0.04 lpe0=0 k3=12 dvt0=2.2 eta0=0 dvt2=0 keta=0 toxe=3n toxp=3.5n toxm=3n
.model subthreshold nmos level=54 version=4.6 vth0=0.3 u0=0.04 k1=0.275 k2=-0.03 lpe0=0 k3=12 dvt0=2.2 eta0=0 dvt2=0 keta=0 toxp=4n
.model control_subthreshold nmos level=54 version=4.6 vth0=0.3 u0=0.04 k1=0.275 k2=-0.03 lpe0=0 k3=12 dvt0=2.2 eta0=0 dvt2=0 keta=0 toxe=4n toxp=4n toxm=3n
.model pmos pmos level=54 version=4.5 vth0=-0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 dtox=0.5n toxp=4n
.model control_pmos pmos level=54 version=4.5 vth0=-0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=4.5n toxp=4n toxm=3n
.model pmos46 pmos level=54 version=4.6 vth0=-0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 dtox=-1n
.model control_pmos46 pmos level=54 version=4.6 vth0=-0.3 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0 toxe=3n toxp=3n toxm=3n
vd d 0 1.5
vg g 0 1.5
vb b 0 -0.5
vlow low 0 0.05
vhigh high 0 2
vmod mod 0 0.45
voff off 0 0.1
vneg neg 0 -0.25
vpd pd 0 -1.5
vpg pg 0 -1.5
vpb pb 0 0.5
m1 d g 0 0 physical w=1u l=0.15u
m2 d g 0 0 control_physical w=1u l=0.15u
m3 d g 0 0 difference w=1u l=0.15u
m4 d g 0 0 control_difference w=1u l=0.15u
m5 d g 0 b positive w=1u l=0.15u
m6 d g 0 b control_positive w=1u l=0.15u
m7 low g 0 b negative w=1u l=0.15u
m8 low g 0 b control_negative w=1u l=0.15u
m9 d mod 0 0 extraction w=10u l=1u
m10 d mod 0 0 control_extraction w=10u l=1u
m11 d g 0 0 large w=4u l=1u nf=2 m=3
m12 d g 0 0 control_large w=4u l=1u nf=2 m=3
m13 d g 0 b electrical w=1u l=0.15u
m14 d g 0 b control_electrical w=1u l=0.15u
m15 d g 0 b both w=1u l=0.15u
m16 d g 0 b control_both w=1u l=0.15u
m17 high g 0 0 base w=10u l=1u
m18 high g 0 0 control_base w=10u l=1u
m19 neg g 0 b reverse w=1u l=0.15u
m20 neg g 0 b control_reverse w=1u l=0.15u
m21 low g 0 b derived w=0.6u l=0.2u
m22 low g 0 b control_derived w=0.6u l=0.2u
m23 d off 0 b subthreshold w=1u l=0.15u
m24 d off 0 b control_subthreshold w=1u l=0.15u
m25 pd pg 0 pb pmos w=1u l=0.15u
m26 pd pg 0 pb control_pmos w=1u l=0.15u
m27 pd pg 0 0 pmos46 w=1u l=0.15u
m28 pd pg 0 0 control_pmos46 w=1u l=0.15u
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[gm] @m28[gds] @m28[gmbs]
