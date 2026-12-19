* BSIM4.5 net card from body_resistance.sp, with written zero junction geometry.
* ngspice-47 gmbs = -2.34527360308555e-5 S. Omitting the junction misses by 1.28% (tolerance 1e-3).
.model net nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50
m1 d g 0 b net w=10u l=1u as=0 ad=0 ps=0 pd=0
vd d 0 3
vg g 0 1.8
vb b 0 0.525
.temp 27
.control
set numdgt=15
op
print @m1[gmbs]
quit
.endc
.end
