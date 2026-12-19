* BSIM4.5.0 impact ionisation with and without SCBE at the same bias.
* SCBE changes the channel current while the substrate current stays fixed.
* With velocity limiting, check the small drain slope near the current plateau.
.model plain nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=0
.model scbe nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1e-2
.model plain_vtl4 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=0 vtl=4e4
.model scbe_vtl4 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1e-2 vtl=4e4
.model plain_vtl2 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=0 vtl=2e4
.model scbe_vtl2 nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=0.3 pscbe2=1e-2 vtl=2e4
.model p_plain_vtl4 pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=-0.3 pscbe2=0 vtl=4e4
.model p_scbe_vtl4 pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=-0.3 pscbe2=1e-2 vtl=4e4
.model p_plain_vtl2 pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=-0.3 pscbe2=0 vtl=2e4
.model p_scbe_vtl2 pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=1e-7 beta0=1 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=6.6469e8 paramchk=0 vth0=-0.3 pscbe2=1e-2 vtl=2e4
m1 d g 0 0 plain w=10u l=1u
m2 d g 0 0 scbe w=10u l=1u
m3 d g 0 0 plain_vtl4 w=10u l=1u
m4 d g 0 0 scbe_vtl4 w=10u l=1u
m5 d g 0 0 plain_vtl2 w=10u l=1u
m6 d g 0 0 scbe_vtl2 w=10u l=1u
* Reverse the same devices by exchanging drain and source.
m7 0 g d 0 plain_vtl4 w=10u l=1u
m8 0 g d 0 scbe_vtl4 w=10u l=1u
m9 0 g d 0 plain_vtl2 w=10u l=1u
m10 0 g d 0 scbe_vtl2 w=10u l=1u
m11 0 gp dp 0 p_plain_vtl4 w=10u l=1u
m12 0 gp dp 0 p_scbe_vtl4 w=10u l=1u
m13 0 gp dp 0 p_plain_vtl2 w=10u l=1u
m14 0 gp dp 0 p_scbe_vtl2 w=10u l=1u
vd d 0 5
vg g 0 1.5
vdp dp 0 -5
vgp gp 0 -1.5
.temp 27
.op
* observe: @m1[id] @m1[isub] @m1[gds] @m2[id] @m2[isub] @m2[gds] @m3[id] @m3[isub] @m3[gm] @m3[gds] @m3[gmbs] @m4[id] @m4[isub] @m4[gm] @m4[gds] @m4[gmbs] @m5[id] @m5[isub] @m5[gm] @m5[gds] @m5[gmbs] @m6[id] @m6[isub] @m6[gm] @m6[gds] @m6[gmbs] @m7[id] @m7[isub] @m7[gm] @m7[gds] @m7[gmbs] @m8[id] @m8[isub] @m8[gm] @m8[gds] @m8[gmbs] @m9[id] @m9[isub] @m9[gm] @m9[gds] @m9[gmbs] @m10[id] @m10[isub] @m10[gm] @m10[gds] @m10[gmbs] @m11[id] @m11[isub] @m11[gm] @m11[gds] @m11[gmbs] @m12[id] @m12[isub] @m12[gm] @m12[gds] @m12[gmbs] @m13[id] @m13[isub] @m13[gm] @m13[gds] @m13[gmbs] @m14[id] @m14[isub] @m14[gm] @m14[gds] @m14[gmbs]
.end
