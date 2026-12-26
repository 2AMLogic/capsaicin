Sweep a subcircuit device with dots in the local name
.subckt s p
Vlocal.part p 0 3
.ends
X1 b s
Rb b 0 1k
.dc v.x1.vlocal.part 0 1 1
.end
