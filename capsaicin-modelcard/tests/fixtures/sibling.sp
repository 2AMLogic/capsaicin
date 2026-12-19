A call with m lets the other calls to its subcircuit take the multiplier
.model n nmos level=1
.subckt dev_n d g s b
.param l = 1 w = 1
mdev_n d g s b n l = {l} w = {w}
.ends dev_n
.subckt dev_o d g s b
.param l = 1 w = 1
mdev_o d g s b n l = {l} w = {w}
.ends dev_o
.subckt mix d g s b
.param l = 1 w = 1
xb d g s b dev_n l = {l} w = {w}
xc d g s b dev_o l = {l} w = {w}
xa d g s b dev_n l = {l} w = {w} m=2
.ends mix
vdd d 0 1
xtop d d 0 0 mix w=1 l=0.5 m=4
.control
op
print @m.xtop.xb.mdev_n[m] @m.xtop.xc.mdev_o[m] @m.xtop.xa.mdev_n[m]
quit
.endc
.end
