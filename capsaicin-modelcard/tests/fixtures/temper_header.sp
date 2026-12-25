A subcircuit parameter named temper does not replace the circuit temperature
.model mn nmos level=1
.subckt stage d g s b temper = 7
.param picked = {temper*1u}
M1 d g s b mn l = 1u w = {picked}
.ends stage
.subckt over d g s b temper = 5
.param picked = {temper*1u}
M1 d g s b mn l = 1u w = {picked}
.ends over
X1 0 0 0 0 stage
X2 0 0 0 0 over temper = 7
.control
op
print @m.x1.m1[w] @m.x2.m1[w]
quit
.endc
.end
