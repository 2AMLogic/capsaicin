Series resistor multipliers at a MOSFET drain
.subckt drive d g s b
rlead d tap 20
rfeed tap di r='100+v(di,s)'
m1 di g s b chan l=1u w=10u
.model chan nmos level=1 vto=0.5 kp=0.0002
.ends drive
.subckt wrap d g s b
xcore d g s b drive m=2
.ends wrap
vdd d 0 1
vgg g 0 2
xtop d g 0 0 wrap
.control
set numdgt=12
op
let terminal = v(xtop.xcore.di)
let ohms = (v(d)-terminal)/(-i(vdd))
print terminal ohms
quit
.endc
.end
