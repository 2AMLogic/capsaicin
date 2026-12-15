* Unknown device: ngspice stops with "circuit not parsed".
.title bad device
V1 in 0 5
X1 in 0 nosuchdevice
.op
.print op v(in)
.end
