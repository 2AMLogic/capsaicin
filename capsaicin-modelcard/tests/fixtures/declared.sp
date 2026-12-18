A declared m consumes the multiplier, and no call below it inherits one
.model n nmos level=1
.subckt leaf d g s b
mdev d g s b n w=1u l=1u
.ends leaf
.subckt dev_n d g s b
.param l = 1 w = 1
mdev_n d g s b n l = {l} w = {w}
.ends dev_n
.subckt mid d g s b m=1
.param l = 1 w = 1
xa d g s b leaf m={m}
xb d g s b leaf
xc d g s b dev_n l = {l} w = {w}
.ends mid
vdd d 0 1
xtop d d 0 0 mid w=1 l=0.5 m=4
.control
op
print @m.xtop.xa.mdev[m] @m.xtop.xb.mdev[m] @m.xtop.xc.mdev_n[m]
quit
.endc
.end
