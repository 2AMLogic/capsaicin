* a NAND stack and pass FETs that conduct with the drain below the source
* observe: y x q r i(vdd) i(va)
vdd vdd 0 1.8
va a 0 1.8
vb b 0 1.1
r1 vdd y 2e4
m1 y a x 0 n w=2e-6 l=2e-7
m2 x b 0 0 n w=2e-6 l=2e-7
* written drain below written source
m3 q a vdd 0 n w=2e-6 l=2e-7
r2 q 0 5e4
m4 r 0 0 vdd p w=2e-6 l=2e-7
r3 vdd r 5e4
.model n nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=0.4 u0=0.04
.model p pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 paramchk=0 vth0=-0.4 u0=0.01
.op
