* BSIM4 saturation coefficient at 125 C. Length and per-finger width move
* effective a1 through zero. The three sizes exercise a rising, constant
* and falling coefficient on the same card.
.temp 125
.model r nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0.275 k2=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 a0=1 b0=0 keta=0 pclm=1.3 alpha0=1e-7 beta0=0.2 a1=0.37848 a2=0.54362 la1=-0.15
.model p pmos level=54 version=4.6 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 vsat=8e4 k1=0.275 k2=0 k3=0 eta0=0.08 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 a0=1 b0=0 keta=0 pclm=1.3 a1=-0.2 a2=0.54362 wa1=1

vds d 0 1.5
vlin lin 0 0.05
vg g 0 1.5
vb b 0 -0.4
vpd pd 0 -1.5
vpg pg 0 -1.5
vpb pb 0 0.4

m1 d g 0 b r l=0.15u w=10u
m2 d g 0 b r l=0.5u w=10u
m3 d g 0 b r l=2u w=10u
m4 lin g 0 b r l=0.15u w=10u
m5 0 g lin b r l=2u w=10u
m6 pd pg 0 pb p w=10u l=0.4u
m7 pd pg 0 pb p w=10u l=0.4u nf=2
m8 pd pg 0 pb p w=10u l=0.4u nf=4
.op
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m1[isub] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m2[isub] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[gm] @m3[gds] @m3[gmbs] @m3[isub] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[gm] @m4[gds] @m4[gmbs] @m4[isub] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[gm] @m5[gds] @m5[gmbs] @m5[isub] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[gm] @m6[gds] @m6[gmbs] @m6[isub] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[gm] @m7[gds] @m7[gmbs] @m7[isub] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[gm] @m8[gds] @m8[gmbs] @m8[isub]
