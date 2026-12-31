* common-source stages with resistive loads, a diode-connected FET and a source follower
* observe: d1 d2 d3 s i(vdd) i(vg)
vdd vdd 0 1.8
vg g 0 0.7
r1 vdd d1 1e4
m1 d1 g 0 0 n w=2e-6 l=2e-7
r2 vdd d2 1e4
m2 d2 d2 0 0 n w=2e-6 l=2e-7
r3 d3 0 1e4
m3 d3 g vdd vdd p w=2e-6 l=2e-7
m4 vdd g s 0 n w=2e-6 l=2e-7
r4 s 0 2e4
.model n nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04
.model p pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=-0.4 u0=0.01
.op
