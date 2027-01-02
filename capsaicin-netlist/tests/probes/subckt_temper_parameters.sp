* Which definitions ngspice substitutes when a subcircuit uses temper.
* observe: no_global no_global_false spelled body transitive conditional explicit_temper overridden overridden_number later_number reads_last reads_final ordinary kept_default equal_left equal_right equal_grouped indirect_left indirect_grouped body_left body_grouped unused unused_chain element_left element_grouped mixed both_local
* No global temper: subckt_parameter_collisions.sp has the cases with one.
.param g=20 p=50

* {4>temper} starts with a number, but is not bound before temper.
X1 no_global s1
.subckt s1 out params: p={4>temper} temper=3
V1 out 0 {p}
.ends
X2 no_global_false s2
.subckt s2 out params: p={4>temper} temper=9
V1 out 0 {p}
.ends
X3 spelled s3
.subckt s3 out params: p={4>Temper} TEMPER=3
V1 out 0 {p}
.ends
X4 body s4
.subckt s4 out
.param p={4>temper} temper=3
V1 out 0 {p}
.ends
X5 transitive s5
.subckt s5 out params: p={4>q} q={temper+2} temper=1
V1 out 0 {p}
.ends
X6 conditional s6
.subckt s6 out params: p={4>g?temper:1} g=3 temper=2
V1 out 0 {p}
.ends
X7 explicit_temper s2 temper=3

* Neither an explicit value nor a later assignment replaces the definition.
X8 overridden s8 p=9
.subckt s8 out params: p={temper} temper=3
V1 out 0 {p}
.ends
X9 overridden_number s9 q=5
.subckt s9 out params: p={q+1} q={temper} temper=3
V1 out 0 {p}
.ends
X10 later_number s10
.subckt s10 out params: p=1 temper=3
.param p={temper+1}
.param p=5
V1 out 0 {p}
.ends

* The definition reads the final values of the call.
X11 reads_last s11 g={g+1}
.subckt s11 out params: p={4>temper?g:0} temper=3 g={a} a=1
V1 out 0 {p}
.ends
X12 reads_final s11 g=6

* An explicit q={p} reads the caller's p, or a default that does not read
* temper.
X13 ordinary s13 p=9 q={p}
.subckt s13 out params: p={temper} q=0 temper=3
V1 out 0 {q}
.ends
X14 kept_default s14 q={p}
.subckt s14 out params: p=8 q=0 temper=3
.param p={temper}
V1 out 0 {q}
.ends

* A name directly before == allows the override. A closing parenthesis
* between the name and the operator changes the result.
X15 equal_left s15 p=9
.subckt s15 out params: p={temper==3} temper=3
V1 out 0 {p}
.ends
X16 equal_right s16 p=9
.subckt s16 out params: p={3==temper} temper=3
V1 out 0 {p}
.ends
X17 equal_grouped s17 p=9
.subckt s17 out params: p={(temper)==3} temper=3
V1 out 0 {p}
.ends

* The same distinction applies through p and in the body.
X18 indirect_left s18 q=8
.subckt s18 out params: q={p==3} p={temper} temper=3
V1 out 0 {q}
.ends
X19 indirect_grouped s19 q=8
.subckt s19 out params: q={(p)==3} p={temper} temper=3
V1 out 0 {q}
.ends
X20 body_left s20 p=9
.subckt s20 out params: p=0 temper=3
.param p={1+Temper == 4}
V1 out 0 {p}
.ends
X21 body_grouped s21 p=9
.subckt s21 out params: p=0 temper=3
.param p={1+(Temper) == 4}
V1 out 0 {p}
.ends

* As in ordinary, q reads the caller's p. Nothing needs the local p,
* so the missing temper is harmless, even through another definition.
X22 unused s22 p=9 q={p}
.subckt s22 out params: p={temper} q=0
V1 out 0 {q}
.ends
X23 unused_chain s23
.subckt s23 out params: p={temper} q={p+1} r={p==50}
V1 out 0 {r}
.ends
* The first p in p==p reads 50 and the second reads 3, even after
* another source has used the deferred definition.
X24 element_left element_grouped mixed both_local s24
.subckt s24 a b c d params: p={temper} temper=3 r={p==p} t={(p)==p}
V1 b 0 {(p)==3}
V2 a 0 {p==3}
V3 c 0 {r}
V4 d 0 {t}
.ends
.op
