Another instance in the deck lets ngspice give the multiplier to a call without m
.model n nmos level=1
.subckt dev_n d g s b
.param l = 1 w = 1
mdev_n d g s b n l = {l} w = {w}
.ends dev_n
.subckt pair d g s b
.param l = 1 w = 1
xa d g s b dev_n l = {l} w = {w}
xb d g s b dev_n l = {l} w = {w}
.ends pair
.subckt pair2 d g s b
.param l = 1 w = 1
xa d g s b dev_n l = {l} w = {w} m=2
xb d g s b dev_n l = {l} w = {w}
.ends pair2
vdd d 0 1
xtop d d 0 0 pair w=1 l=0.5 m=4
xt2 d d 0 0 pair2 w=1 l=0.5 m=4
.control
op
print @m.xtop.xa.mdev_n[m] @m.xtop.xb.mdev_n[m]
print @m.xt2.xa.mdev_n[m] @m.xt2.xb.mdev_n[m]
quit
.endc
.end
