* forward-biased bulk junctions of both polarities, the bulk fed through a resistor
* observe: bn bp dn dp i(vdd)
vdd vdd 0 1.8
vg g 0 0.9
r1 vdd bn 1e4
r2 vdd dn 1e4
m1 dn g 0 bn n w=2e-6 l=2e-7 ad=1e-12 as=1e-12 pd=4e-6 ps=4e-6
r3 bp 0 1e4
r4 dp 0 1e4
m2 dp g vdd bp p w=2e-6 l=2e-7 ad=1e-12 as=1e-12 pd=4e-6 ps=4e-6
.model n nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04
.model p pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=-0.4 u0=0.01
.op
