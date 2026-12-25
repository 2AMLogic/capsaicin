A global parameter named temper does not replace the circuit temperature
.model mn nmos level=1
.param temper = 7
.subckt stage d g s b
.param picked = {temper*1u}
M1 d g s b mn l = 1u w = {picked}
.ends stage
X1 0 0 0 0 stage
.control
op
print @m.x1.m1[w]
quit
.endc
.end
