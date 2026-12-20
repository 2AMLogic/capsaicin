The multiplier stops at the first call without m
.model n nmos level=1
.subckt leaf d g s b
mdev d g s b n w=1u l=1u
.ends leaf
.subckt dev_n d g s b
.param l = 1 w = 1
xi d g s b leaf m=5
xj d g s b leaf
.ends dev_n
.subckt mid d g s b
.param l = 1 w = 1
xa d g s b dev_n l = {l} w = {w}
xb d g s b dev_n l = {l} w = {w}
.ends mid
vdd d 0 1
xtop d d 0 0 mid w=1 l=0.5 m=4
.control
op
print @m.xtop.xa.xi.mdev[m] @m.xtop.xa.xj.mdev[m] @m.xtop.xb.xi.mdev[m] @m.xtop.xb.xj.mdev[m]
quit
.endc
.end
