* Gate current at W = L = 1 um, single geometry setup by AC analysis at 1 MHz.
* reltol: 1e-3
.model cgso nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgso=-5e-10
m1a d1a g1a s1a b1a cgso w=1u l=1u
vd1as d1a 0 0.05 ac 0
vg1as g1a 0 -2 ac 0
vs1as s1a 0 0 ac 1
vb1as b1a 0 -0.2 ac 0
.model cgdo nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgdo=-5e-10
m2a d2a g2a s2a b2a cgdo w=1u l=1u
vd2ad d2a 0 0.05 ac 1
vg2ad g2a 0 -2 ac 0
vs2ad s2a 0 0 ac 0
vb2ad b2a 0 -0.2 ac 0
.model cgsl nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 dlc=1e-8 cgsl=5e-10
m3a d3a g3a s3a b3a cgsl w=1u l=1u
vd3as d3a 0 0.05 ac 0
vg3as g3a 0 -2 ac 0
vs3as s3a 0 0 ac 1
vb3as b3a 0 -0.2 ac 0
.model cgdl nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 dlc=1e-8 cgdl=5e-10
m4a d4a g4a s4a b4a cgdl w=1u l=1u
vd4ad d4a 0 0.05 ac 1
vg4ad g4a 0 -2 ac 0
vs4ad s4a 0 0 ac 0
vb4ad b4a 0 -0.2 ac 0
.model ckappas nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgsl=1e-9 ckappas=0.001
m5a d5a g5a s5a b5a ckappas w=1u l=1u
vd5as d5a 0 0.05 ac 0
vg5as g5a 0 -2 ac 0
vs5as s5a 0 0 ac 1
vb5as b5a 0 -0.2 ac 0
.model ckappad nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgdl=1e-9 ckappad=0.001
m6a d6a g6a s6a b6a ckappad w=1u l=1u
vd6ad d6a 0 0.05 ac 1
vg6ad g6a 0 -2 ac 0
vs6ad s6a 0 0 ac 0
vb6ad b6a 0 -0.2 ac 0
.model body45 nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgbo=-5e-10
m7a d7a g7a s7a b7a body45 w=1u l=1u
vd7ab d7a 0 0.05 ac 0
vg7ab g7a 0 -2 ac 0
vs7ab s7a 0 0 ac 0
vb7ab b7a 0 -0.2 ac 1
.model dwc45 nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 dwc=-2e-8
m8a d8a g8a s8a b8a dwc45 w=1u l=1u
vd8ab d8a 0 0.05 ac 0
vg8ab g8a 0 -2 ac 0
vs8ab s8a 0 0 ac 0
vb8ab b8a 0 -0.2 ac 1
.model body46 nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.6 cgbo=-5e-10
m9a d9a g9a s9a b9a body46 w=1u l=1u
vd9ab d9a 0 0.05 ac 0
vg9ab g9a 0 -2 ac 0
vs9ab s9a 0 0 ac 0
vb9ab b9a 0 -0.2 ac 1
.model dwc46 nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.6 dwc=-2e-8
m10a d10a g10a s10a b10a dwc46 w=1u l=1u
vd10ab d10a 0 0.05 ac 0
vg10ab g10a 0 -2 ac 0
vs10ab s10a 0 0 ac 0
vb10ab b10a 0 -0.2 ac 1
.end
