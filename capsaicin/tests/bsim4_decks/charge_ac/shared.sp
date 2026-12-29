* Overlap cards shared by two widths, gate current by AC analysis at 1 MHz.
* reltol: 1e-3
.model cgso nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgso=-5e-10
m1a d1a g1a s1a b1a cgso w=1u l=1u
vd1a d1a 0 0.05 ac 0
vg1a g1a 0 -2 ac 0
vs1a s1a 0 0 ac 1
vb1a b1a 0 -0.2 ac 0
m1b d1b g1b s1b b1b cgso w=2u l=1u
vd1b d1b 0 0.05 ac 0
vg1b g1b 0 -2 ac 0
vs1b s1b 0 0 ac 1
vb1b b1b 0 -0.2 ac 0
.model cgdo nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgdo=-5e-10
m2a d2a g2a s2a b2a cgdo w=1u l=1u
vd2a d2a 0 0.05 ac 1
vg2a g2a 0 -2 ac 0
vs2a s2a 0 0 ac 0
vb2a b2a 0 -0.2 ac 0
m2b d2b g2b s2b b2b cgdo w=2u l=1u
vd2b d2b 0 0.05 ac 1
vg2b g2b 0 -2 ac 0
vs2b s2b 0 0 ac 0
vb2b b2b 0 -0.2 ac 0
.model cgsl nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 dlc=1e-8 cgsl=5e-10
m3a d3a g3a s3a b3a cgsl w=1u l=1u
vd3a d3a 0 0.05 ac 0
vg3a g3a 0 -2 ac 0
vs3a s3a 0 0 ac 1
vb3a b3a 0 -0.2 ac 0
m3b d3b g3b s3b b3b cgsl w=2u l=1u
vd3b d3b 0 0.05 ac 0
vg3b g3b 0 -2 ac 0
vs3b s3b 0 0 ac 1
vb3b b3b 0 -0.2 ac 0
.model cgdl nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 dlc=1e-8 cgdl=5e-10
m4a d4a g4a s4a b4a cgdl w=1u l=1u
vd4a d4a 0 0.05 ac 1
vg4a g4a 0 -2 ac 0
vs4a s4a 0 0 ac 0
vb4a b4a 0 -0.2 ac 0
m4b d4b g4b s4b b4b cgdl w=2u l=1u
vd4b d4b 0 0.05 ac 1
vg4b g4b 0 -2 ac 0
vs4b s4b 0 0 ac 0
vb4b b4b 0 -0.2 ac 0
.model ckappas nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgsl=1e-9 ckappas=0.001
m5a d5a g5a s5a b5a ckappas w=1u l=1u
vd5a d5a 0 0.05 ac 0
vg5a g5a 0 -2 ac 0
vs5a s5a 0 0 ac 1
vb5a b5a 0 -0.2 ac 0
m5b d5b g5b s5b b5b ckappas w=2u l=1u
vd5b d5b 0 0.05 ac 0
vg5b g5b 0 -2 ac 0
vs5b s5b 0 0 ac 1
vb5b b5b 0 -0.2 ac 0
.model ckappad nmos level=54 vth0=0.4 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.5 k2=0 lpe0=0 lpeb=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 paramchk=0 version=4.5 cgdl=1e-9 ckappad=0.001
m6a d6a g6a s6a b6a ckappad w=1u l=1u
vd6a d6a 0 0.05 ac 1
vg6a g6a 0 -2 ac 0
vs6a s6a 0 0 ac 0
vb6a b6a 0 -0.2 ac 0
m6b d6b g6b s6b b6b ckappad w=2u l=1u
vd6b d6b 0 0.05 ac 1
vg6b g6b 0 -2 ac 0
vs6b s6b 0 0 ac 0
vb6b b6b 0 -0.2 ac 0
.end
