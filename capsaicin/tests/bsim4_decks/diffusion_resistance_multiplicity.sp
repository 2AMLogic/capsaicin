* BSIM4 impact ionisation behind terminal resistances with m=3.
* Repeat the forward and reverse devices from diffusion_resistance.sp,
* with diffusion alone (m1, m2) and in series with rdsmod 1 (m3, m4).
* Multiplicity scales the currents and conductances at the same intrinsic biases.
.model impact nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-6 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 beta0=10
.model hitboth nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=10 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-6 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 beta0=10 rdsmod=1
m1 d g 0 0 impact w=1u l=0.15u nrs=1 nrd=1 m=3
m2 0 g d 0 impact w=1u l=0.15u nrs=1 nrd=1 m=3
m3 d g 0 0 hitboth w=1u l=0.15u nrs=1 nrd=1 m=3
m4 0 g d 0 hitboth w=1u l=0.15u nrs=1 nrd=1 m=3
vd d 0 3
vg g 0 1.5
.op
* observe: @m1[id] @m1[isub] @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[gm] @m1[gds] @m1[gmbs] @m2[id] @m2[isub] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[gm] @m2[gds] @m2[gmbs] @m3[id] @m3[isub] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[gm] @m3[gds] @m3[gmbs] @m4[id] @m4[isub] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[gm] @m4[gds] @m4[gmbs]
