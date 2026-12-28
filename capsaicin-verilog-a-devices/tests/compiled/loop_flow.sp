* A forward flow read and a separate loop share V(k).
Vk k 0 1
Vo o 0 0
Vq q 0 0
Va aux 0 0
Vo2 o2 0 0
Vq2 q2 0 0
Va2 aux2 0 0
N1 o q k aux implicit_branch
N2 o2 q2 k aux2 declared_branch
.model implicit_branch loop_flow
.model declared_branch declared_loop_flow
.control
pre_osdi loop_flow.osdi
op
set numdgt=15
print -i(vo)
print -i(vq)
print -i(va)
print -i(vo2)
print -i(vq2)
print -i(va2)
.endc
.end
