A subcircuit that declares nothing refuses the multiplier its call did not pass
.model n nmos level=1
.subckt leaf d g s b
m0 d g s b n w=1u l=1u
.ends leaf
.subckt outer d g s b
x0 d g s b leaf
.ends outer
vdd d 0 1
xtop d d 0 0 outer m=3
.control
op
print @m.xtop.x0.m0[m]
quit
.endc
.end
