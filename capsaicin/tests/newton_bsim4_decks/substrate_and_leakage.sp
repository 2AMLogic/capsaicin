* impact ionisation into a resistive bulk, gate-induced drain leakage and a substrate network
* observe: d1 b1 d2 d3 d4 i(vdd) i(vh)
vdd vdd 0 1.8
vh h 0 2.5
vg g 0 0.9
r1 h d1 100
m1 d1 g 0 b1 ni w=2e-6 l=2e-7
r2 b1 0 2e4
* off, the drain high against the gate
r3 h d2 1e6
m2 d2 0 0 0 nl w=2e-6 l=2e-7
r4 h d3 100
m3 d3 g 0 0 nr w=2e-6 l=2e-7
r5 0 d4 1e6
m4 d4 h h h pl w=2e-6 l=2e-7
.model ni nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04 alpha0=1e-6 beta0=10
.model nl nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04 agidl=1e-4 bgidl=1e9 cgidl=0.5 egidl=0.8
.model pl pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=-0.4 u0=0.01 agidl=1e-4 bgidl=1e9 cgidl=0.5 egidl=0.8
.model nr nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=50 rbps=50 rbpd=50 rbsb=50 rbdb=50
.op
