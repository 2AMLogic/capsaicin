* Subcircuit used by include_lib.sp
.subckt rc a b params: r=1k c=1n
R1 a b {r}
C1 b 0 {c}
.ends rc
