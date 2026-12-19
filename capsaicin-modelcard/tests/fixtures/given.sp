A subcircuit that declares nothing takes the multiplier when a call gives it one
.model n nmos level=1
.subckt leaf d g s b
mdev d g s b n w=1u l=1u
.ends leaf
.subckt outer d g s b
x0 d g s b leaf
x1 d g s b leaf m=2
.ends outer
vdd d 0 1
xtop d d 0 0 outer m=3
.control
op
print @m.xtop.x0.mdev[m] @m.xtop.x1.mdev[m]
quit
.endc
.end
