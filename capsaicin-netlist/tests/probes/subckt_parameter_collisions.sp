* One call's explicit values, formal defaults and body assignments share names.
* observe: body_vs_explicit default_reads_body explicit_reads_formal explicit_reads_body control self_default self_explicit swap_a swap_b reads_expr keeps_place body_moves depends_first late_level explicit_literal signed superseded nested_outer nested_caller nested_callee body_y header_y number_left name_left inclusive grouped trailing explicit_comparison body_conditional spaced_literal grouped_literal plus_minus plus_minus_explicit plus_minus_less plus spaced_minus continued_minus continued_sign continued_less local_temper local_temper_name local_temper_false
.param g=7 a=1 p=100 temper=7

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

* With y in the body, p precedes g in the header's dependency order.
* With y in the header, g and p tie there and g stays first.
X18 body_y s18 p={g}
.subckt s18 out params: g={x} p={y} x=5
.param y=3
V1 out 0 {p}
.ends
X19 header_y s19 p={g}
.subckt s19 out params: g={x} p={y} x=5 y=3
V1 out 0 {p}
.ends

* The comparison starting with 4 runs before g=3. Reversing the operands,
* using >=, grouping the comparison or leaving a trailing space delays it.
X20 number_left s20
.subckt s20 out params: p={4>g}
.param g=3
V1 out 0 {p}
.ends
X21 name_left s21
.subckt s21 out params: p={g<4}
.param g=3
V1 out 0 {p}
.ends
X22 inclusive s22
.subckt s22 out params: p={4>=g}
.param g=3
V1 out 0 {p}
.ends
X23 grouped s23
.subckt s23 out params: p={(4>g)}
.param g=3
V1 out 0 {p}
.ends
X24 trailing s24
.subckt s24 out params: p={4>g }
.param g=3
V1 out 0 {p}
.ends

* An explicit comparison in p's original slot before g moves behind g.
X25 explicit_comparison s25 p={4>g}
.subckt s25 out params: p=0 g=3
V1 out 0 {p}
.ends
* A conditional in the body can also read the caller's g.
X26 body_conditional s26
.subckt s26 out
.param p={4>g?1:0} g=3
V1 out 0 {p}
.ends

* The space in the body and the parentheses on the call keep g after p.
X27 spaced_literal s27 p={g}
.subckt s27 out params: p=0
.param g={5 }
V1 out 0 {p}
.ends
X28 grouped_literal s14 p={g} g={(5)}

* A second sign keeps the value in place. One sign does not, even after a
* space.
X29 plus_minus s29 p={g}
.subckt s29 out params: p=0 g={+-5}
V1 out 0 {p}
.ends
X30 plus_minus_explicit s14 p={g} g={+-5}
X31 plus_minus_less s31 p={g}
.subckt s31 out params: p=0 g={+-5<4}
V1 out 0 {p}
.ends
X32 plus s14 p={g} g={+5}
X33 spaced_minus s14 p={g} g={ -5}
* The + that continues a line is neither a sign nor an operator.
X34 continued_minus s14 p={g} g={
+-5}
X35 continued_sign s14 p={g} g={-
+5}
X36 continued_less s14 p={g} g={4<
+5}

* Unlike number_left, {4>temper} uses the local temper and not the global.
* subckt_temper_parameters.sp has the rest of that rule.
X37 local_temper s37
.subckt s37 out params: p={4>temper} temper=3
V1 out 0 {p}
.ends
X38 local_temper_name s38
.subckt s38 out params: p={temper<4} temper=3
V1 out 0 {p}
.ends
X39 local_temper_false s37 temper=9
.op
