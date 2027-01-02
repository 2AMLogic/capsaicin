* One call's explicit values, formal defaults and body assignments share names.
* observe: body_vs_explicit default_reads_body explicit_reads_formal explicit_reads_body control self_default self_explicit swap_a swap_b reads_expr keeps_place body_moves depends_first late_level explicit_literal signed superseded nested_outer nested_caller nested_callee
.param g=7 a=1 p=100

* The five cases of issue 711.
X1 body_vs_explicit s1 p=20
.subckt s1 out params: p=1
.param p=3
V1 out 0 {p}
.ends
X2 default_reads_body s2
.subckt s2 out params: p={g}
.param g=3
V1 out 0 {p}
.ends
X3 explicit_reads_formal s3 p={g}
.subckt s3 out params: p=0 g=5
V1 out 0 {p}
.ends
X4 explicit_reads_body s4 p={g}
.subckt s4 out params: p=0
.param g=5
V1 out 0 {p}
.ends
X5 control s1

* A self-reference reads the caller: not the replaced default, not itself.
X6 self_default s6
.subckt s6 out params: p=1
.param p={p+1}
V1 out 0 {p}
.ends
X7 self_explicit s1 p={p+1}

* Explicit expressions follow the formal list, not the call.
X8 swap_a swap_b s8 g={a} a={g}
.subckt s8 x y params: a=5 g=6
V1 x 0 {a}
V2 y 0 {g}
.ends

* g is an expression, so p={g} reads it only when g is defined earlier.
X9 reads_expr s9 p={g}
.subckt s9 out params: g={a+4} p=0
V1 out 0 {p}
.ends
X10 keeps_place s10 p={g}
.subckt s10 out params: p=0 g={a+4}
V1 out 0 {p}
.ends
* The body assignment to p moves it after g.
X11 body_moves s11 p={g}
.subckt s11 out params: p=0
.param g={a+4}
.param p=3
V1 out 0 {p}
.ends
* The replaced default p={r} still puts p after g; g={r} puts g after p.
X12 depends_first s12 p={g}
.subckt s12 out params: p={r} r=0 g={a+4}
V1 out 0 {p}
.ends
X13 late_level s13 p={g}
.subckt s13 out params: g={r} r={a+2} p=0
V1 out 0 {p}
.ends

* A plain number is bound first, on the call or in braces.
X14 explicit_literal s14 p={g} g=9
.subckt s14 out params: p=0 g={a+4}
V1 out 0 {p}
.ends
X15 signed s15 p={g}
.subckt s15 out params: p=0 g={-5}
V1 out 0 {p}
.ends
* The superseded g={r} does not delay g.
X16 superseded s16 p={g}
.subckt s16 out params: p=0
.param g={r}
.param g={a+1}
.param p=0
.param r={a+2}
V1 out 0 {p}
.ends

* Inside an instance the caller's g is 11, and the global one is hidden.
X17 nested_outer nested_caller nested_callee s17 g={a+10}
.subckt s17 x y z params: g=1
V1 x 0 {g}
Xa y s10 p={g}
Xb z s3 p={g}
.ends
.op
