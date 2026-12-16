* BSIM4.5.0 DC edge cases on variants of the base card in current_terms.sp.
.model base nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model oxide nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model oxide_offset nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dtox=5e-10
.model swing_off nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dvt1=0 cdsc=0
.model swing_limited nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dvt1=0 cdsc=1e-15
.model swing_biased nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 dvt2=-0.5 cdscb=1e-4 cdscd=2e-4
.model impact nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=1e-7 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 beta0=10
.model resistance nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=200 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=8e4 pscbe1=1e8 pscbe2=0 paramchk=0
.model dibl nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0.39 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0
.model dibl_body nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0.39 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 pdiblcb=0.1
.model threshold nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 mobmod=1
mzero d0 g 0 0 base w=10u l=1u
mzero_rds d0 g 0 0 resistance w=10u l=0.15u
mmult d g 0 0 base w=10u l=1u m=2
moxide d g 0 0 oxide w=10u l=1u
moxide_offset d g 0 0 oxide_offset w=10u l=1u
mswing_off d g 0 0 swing_off w=10u l=1u
mswing_limited d g 0 0 swing_limited w=10u l=1u
mswing_biased d glow 0 b swing_biased w=10u l=0.15u
mimpact dr gr 0 dr impact w=10u l=1u
mimpact_mult dr gr 0 dr impact w=10u l=1u m=2
mrds d g 0 0 resistance w=10u l=0.15u
mdibl dh g 0 0 dibl w=10u l=0.15u
mdibl_b dh g 0 b dibl_body w=10u l=0.15u
mvth d g 0 0 threshold w=10u l=1u
vd0 d0 0 0
vd d 0 0.5
vdh dh 0 3
vg g 0 1.5
vglow glow 0 0.3
vb b 0 -1.5
vdr dr 0 -3
vgr gr 0 -1.5
.op
* observe: @mzero[vdseff] @mzero[id] @mzero[gm] @mzero[gds] @mzero[gmbs] @mzero_rds[vdseff] @mzero_rds[id] @mzero_rds[gm] @mzero_rds[gds] @mzero_rds[gmbs] @mmult[vth] @mmult[id] @mmult[gm] @mmult[gds] @mmult[gmbs] @moxide[vgsteff] @moxide[id] @moxide[gm] @moxide_offset[vgsteff] @moxide_offset[id] @moxide_offset[gm] @mswing_off[vgsteff] @mswing_off[id] @mswing_off[gm] @mswing_off[gds] @mswing_off[gmbs] @mswing_limited[vgsteff] @mswing_limited[id] @mswing_limited[gm] @mswing_limited[gds] @mswing_limited[gmbs] @mswing_biased[vgsteff] @mswing_biased[id] @mswing_biased[gm] @mswing_biased[gds] @mswing_biased[gmbs] @mimpact[id] @mimpact[isub] @mimpact_mult[id] @mimpact_mult[isub] @mrds[vdsat] @mrds[vdseff] @mrds[id] @mrds[gm] @mrds[gds] @mrds[gmbs] @mdibl[vdsat] @mdibl[id] @mdibl[gm] @mdibl[gds] @mdibl[gmbs] @mdibl_b[id] @mdibl_b[gm] @mdibl_b[gds] @mdibl_b[gmbs] @mvth[vth]
