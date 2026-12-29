* Signed gate-source capacitance near the onset of inversion with poly depletion.
* reltol: 2e-5
* observe: @m1[cgs] @m2[cgs]
.model poly1 nmos level=54 version=4.5 ngate=2e18 paramchk=0 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0
m1 0 g 0 b poly1 w=100u l=1u
.model poly2 nmos level=54 version=4.6 ngate=2e18 paramchk=0 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0
m2 0 g 0 b poly2 w=100u l=1u
vg g 0 0.896
vb b 0 -0.5
.op
