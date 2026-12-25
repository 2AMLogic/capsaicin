A series resistor under a parameter named temper follows the circuit temperature
.model n nmos level=1 vto=0.5 kp=0.0002
.subckt stage d g s b
.param temper = 7
m1 di g s b n l=1u w=10u
r1 di d '10*(1+0.001*(temper-27))'
.ends stage
vdd d 0 1
vgg g 0 2
xtop d g 0 0 stage
.control
set numdgt=12
op
let terminal = v(xtop.di)
let ohms = (v(d)-terminal)/(-i(vdd))
print terminal ohms
quit
.endc
.end
