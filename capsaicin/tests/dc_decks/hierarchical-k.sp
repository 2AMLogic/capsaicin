Hierarchical coupled inductor
.subckt coil p
L1 p 0 2m
.ends
X1 a coil
L2 b 0 1m
K1 l.x1.l1 L2 0.5
I1 0 a 1m
I2 0 b 2m
.op
.end
