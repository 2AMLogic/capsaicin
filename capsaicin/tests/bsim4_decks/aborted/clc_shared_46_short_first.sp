* Two lengths on one model. Only the 1 um device has negative scaled clc.
* refuse: clc
.model card nmos level=54 version=4.6 paramchk=0 clc=1e-7 lclc=-2e-7 cle=2
m1 d g 0 b card w=1u l=1u
m2 d g 0 b card w=1u l=3u
vd d 0 0.05
vg g 0 1
vb b 0 -0.2
.op
* observe: @m1[qg] @m2[qg]
