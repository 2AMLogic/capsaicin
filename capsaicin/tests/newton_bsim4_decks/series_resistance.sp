* internal drain and source nodes: diffusion squares and the bias-dependent external resistances of rdsmod = 1
* observe: d1 d2 d3 d4 s1 i(vdd)
vdd vdd 0 1.8
vg g 0 1.2
r1 vdd d1 1e3
m1 d1 g s1 0 ns w=2e-6 l=2e-7 nrd=10 nrs=10
r5 s1 0 100
r2 d2 0 1e3
m2 d2 0 vdd vdd ps w=4e-6 l=2e-7 nrd=10 nrs=10
r3 vdd d3 1e3
m3 d3 g 0 0 nx w=2e-6 l=2e-7
r4 vdd d4 1e3
m4 d4 g 0 0 ns w=2e-6 l=2e-7 nrd=5 m=3
.model ns nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04 rsh=200
.model ps pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=-0.4 u0=0.01 rsh=200
.model nx nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04 rdsmod=1 rsw=400 rdw=400 prwg=1 prwb=0.1
.op
