* Nested calls see the resolved parameters of their enclosing instances.
* observe: in_default in_body in_element formal fallback explicit parent_only mixed first second third late own nearest ancestor near_arg far_arg nested_self
.param g=7
Xbody in_default in_body in_element explicit parent_only mixed body_scope
Xformal formal nested_self formal_scope
Xglobal fallback empty_scope
Xfirst first repeated g=20
Xsecond second repeated g=30
Xthird third repeated
Xlate late late_scope
Xouter own nearest ancestor near_arg far_arg outer

* A body parameter can supply a default, another assignment or a value.
* Only the enclosing instance defines h.
.subckt body_scope a b c d e f
.param g=20
.param h={g*2}
X1 a read_default
X2 b read_body
X3 c direct
X4 d sum p={g+1}
X5 e read_parent
X6 f mixed_args q={h}
.ends body_scope
.subckt read_default out params: p={g+1}
V1 out 0 {p}
.ends read_default
.subckt read_body out
.param b={g}
V1 out 0 {b}
.ends read_body
.subckt direct out
V1 out 0 {g}
.ends direct
.subckt read_parent out params: p={g+1}
.param q={h+1}
V1 out 0 {p+q}
.ends read_parent
.subckt mixed_args out params: p=1 q=0
.param r={g+3}
V1 out 0 {p+q+r}
.ends mixed_args

* The same child sees a formal parameter or falls back to the global.
.subckt formal_scope out checked params: g=20
X1 out sum
X2 checked self_ref
.ends formal_scope
.subckt empty_scope out
X1 out sum
.ends empty_scope
.subckt sum out params: p={g+1}
V1 out 0 {p+g}
.ends sum

* The self-reference reads the parent's g while early waits for the local g.
.subckt self_ref out
.param early={g}
.param g={g+6}
V1 out 0 {early}
.ends self_ref

* Each call has its own bindings, including assignments after the X line.
.subckt repeated out params: g=1
X1 out body_sum
.ends repeated
.subckt late_scope out
X1 out body_sum
.param g=20
.ends late_scope
.subckt body_sum out params: p={g+1}
.param b={p+g}
V1 out 0 {b}
.ends body_sum

* Local, parent and grandparent bindings in elements and X arguments.
.subckt outer a b c d e
.param g=10
Xnear a b d near
Xpass c e pass
.param g=20
.ends outer
.subckt near a b d params: g=30
Xown a own_value
Xdirect b direct
Xarg d arg q={g}
.ends near
.subckt pass c e
Xdirect c direct
Xarg e arg q={g}
.ends pass
.subckt own_value out
.param g=40
V1 out 0 {g}
.ends own_value
.subckt arg out params: q=0
V1 out 0 {q}
.ends arg
.op
