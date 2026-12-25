A parameter named pi, e, time or hertz does replace the built-in
.model mn nmos level=1
.subckt stage d g s b
.param pi = 7 e = 7 time = 7 hertz = 7
M1 d g s b mn l = 1u w = {pi*1u}
M2 d g s b mn l = 1u w = {e*1u}
M3 d g s b mn l = 1u w = {time*1u}
M4 d g s b mn l = 1u w = {hertz*1u}
.ends stage
X1 0 0 0 0 stage
.control
op
print @m.x1.m1[w] @m.x1.m2[w] @m.x1.m3[w] @m.x1.m4[w]
quit
.endc
.end
