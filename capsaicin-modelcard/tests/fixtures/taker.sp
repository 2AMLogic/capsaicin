A call with m under one sibling lets the other calls to its subcircuit take the multiplier
.model n nmos level=1
.subckt dev_n d g s b
.param l = 1 w = 1
mdev_n d g s b n l = {l} w = {w}
.ends dev_n
.subckt dev_m2 d g s b
.param l = 1 w = 1
xm d g s b dev_n l = {l} w = {w} m=2
.ends dev_m2
.subckt pairx d g s b
.param l = 1 w = 1
xa d g s b dev_n l = {l} w = {w}
xc d g s b dev_m2 l = {l} w = {w}
.ends pairx
vdd d 0 1
xtop d d 0 0 pairx w=1 l=0.5 m=4
.control
op
print @m.xtop.xa.mdev_n[m] @m.xtop.xc.xm.mdev_n[m]
quit
.endc
.end
