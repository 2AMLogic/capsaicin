* On 4.5 the last geometry passes the clc check, leaving the short device with negative clc.
* reltol: 2e-5
* observe: @m1[qg] @m1[cgg] @m1[id] @m2[qg] @m2[cgg] @m2[id]
.model card nmos level=54 version=4.5 paramchk=0 clc=1e-7 lclc=-2e-7 cle=2
m1 d g 0 b card w=1u l=1u
m2 d g 0 b card w=1u l=3u
vd d 0 0.05
vg g 0 1
vb b 0 -0.2
.op
