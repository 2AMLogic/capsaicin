One implicit multiplier through a nested call without one
.model n nmos level=1
.subckt dev_n d g s b
.param l = 1 w = 1
mdev_n d g s b n l = {l} w = {w}
.ends dev_n
.subckt dev_n_pair d g s b
.param l = 1 w = 1
xa d g s b dev_n l = {l} w = {w}
xb d g s b dev_n l = {l} w = {w}
.ends dev_n_pair
vdd d 0 1
xtop d d 0 0 dev_n_pair w=1 l=0.5 m=4
.control
op
print @m.xtop.xa.mdev_n[m] @m.xtop.xb.mdev_n[m]
quit
.endc
.end
