The multiplier a call does not take is a parameter where it lands, and goes no further
.model n nmos level=1
.subckt leaf2 d g s b
mdev2 d g s b n w=1u l=1u
.ends leaf2
.subckt dev_u d g s b
.param l = 1 w = 1
mdev_n d g s b n l = {l} w = {w*m}
xk d g s b leaf2
.ends dev_u
.subckt pair d g s b
.param l = 1 w = 1
xa d g s b dev_u l = {l} w = {w}
.ends pair
vdd d 0 1
xtop d d 0 0 pair w=1 l=0.5 m=4
.control
op
print @m.xtop.xa.mdev_n[m] @m.xtop.xa.mdev_n[w] @m.xtop.xa.xk.mdev2[m] @m.xtop.xa.xk.mdev2[w]
quit
.endc
.end
