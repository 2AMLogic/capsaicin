* BSIM4 mobMod = 3, the high-k mobility model of the 4.6 line ((5.13) of the 4.6 manual), with a nonzero ud, at
* Vds = 0.05 V, Vgs = 1.5 V, Vbs = 0 V, on 10 um x 1 um devices. The cards are the `base` card of
* ../mobility_high_k.sp with ud written. The `ud` term of the high-k model is not what (5.13) prints
* and its form is not located (docs/bsim4.md, "The high-k mobility model"), so the DC core refuses a
* nonzero ud at both current entry points and gives the threshold, which the mobility does not reach.
* ngspice-47 prints @m1[vth] = 2.999999999999579e-01 V, @m1[id] = 5.605490419047687e-18 A with
* ud = 1e16, @m2[id] = 5.605490419031375e-16 A with ud = 1e14 and @m3[id] = 1.906033306699278e-03 A
* with ud = -1e16, where the degradation is negative and the mobility's denominator is limited.
* m4, the same card with ud = 0, is held (../mobility_high_k.sp, m1): @m4[id] = 1.907064720638448e-04 A.
* reltol: 2e-4
.temp 27
.model ud16 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=1e16 ub=0 ua1=0 ub1=0 uc1=0
.model ud14 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=1e14 ub=0 ua1=0 ub1=0 uc1=0
.model udneg nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=-1e16 ub=0 ua1=0 ub1=0 uc1=0
.model ud0 nmos level=54 version=4.6 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 mobmod=3 ua=1e-09 uc=-4.65e-11 ud=0 ub=0 ua1=0 ub1=0 uc1=0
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
