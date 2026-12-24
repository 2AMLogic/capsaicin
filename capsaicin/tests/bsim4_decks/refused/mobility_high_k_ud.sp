* BSIM4 mobMod = 3, the high-k mobility model of the 4.6 line, with a nonzero ud, at Vds = 0.05 V,
* Vgs = 1.5 V, Vbs = 0 V, on 10 um x 1 um devices, away from the card's tnom of 27 C. The cards are the `base`
* card of ../mobility_high_k.sp with ud written. The `ud` term is held at tnom alone (../mobility_high_k_ud.sp):
* away from it the slope of 1 / X2 departs from the term the core forms by a relative 4.9e-3 at 125 C and
* 4.1e-3 at -40 C, and by 1.0e-2 at voff = 0.1 V, on a form that is not located (docs/bsim4.md, "The high-k
* mobility model"), so
* the DC core refuses a nonzero ud at both current entry points there and gives the threshold, which the
* mobility does not reach. ngspice-47 prints @m1[vth] = 2.640846243544473e-01 V, @m1[id] = 4.699779062509305e-18 A
* with ud = 1e16, @m2[id] = 4.699779062492304e-16 A with 1e14 and @m3[id] = 1.287349185743558e-03 A with -1e16,
* where the degradation is negative and the mobility's denominator is limited. m4, the same card with ud = 0,
* is held (../mobility_high_k_temperature.sp): @m4[id] = 1.287805315205723e-04 A.
* reltol: 2e-4
.temp 125
.model ud16 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ub=0 ua1=0 ub1=0 uc1=0 ud=1e16
.model ud14 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ub=0 ua1=0 ub1=0 uc1=0 ud=1e14
.model udneg nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ub=0 ua1=0 ub1=0 uc1=0 ud=-1e16
.model ud0 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ub=0 ua1=0 ub1=0 uc1=0 ud=0
m1 d g 0 0 ud16 w=10u l=1u
m2 d g 0 0 ud14 w=10u l=1u
m3 d g 0 0 udneg w=10u l=1u
m4 d g 0 0 ud0 w=10u l=1u
vd d 0 0.05
vg g 0 1.5
.control
set numdgt=15
op
print @m1[vth] @m1[id] @m2[id] @m3[id] @m4[id]
quit
.endc
.end
