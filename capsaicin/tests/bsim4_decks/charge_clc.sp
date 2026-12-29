* Nonnegative scaled clc, including a negative base rescued by its length term.
* Each out-of-range capmod resets to 2 on its release line.
* reltol: 2e-5
* observe: @m1[qg] @m1[cgg] @m2[qg] @m2[cgg] @m3[qg] @m3[cgg]
.model positive nmos level=54 version=4.5 paramchk=0 capmod=3 clc=-1e-7 lclc=2e-7 cle=2
.model zero nmos level=54 version=4.6 paramchk=0 capmod=-1 clc=1e-7 lclc=-2e-7 cle=2
.model long nmos level=54 version=4.6 paramchk=0 capmod=3 clc=1e-7 lclc=-2e-7 cle=2
m1 d g 0 b positive w=1u l=1u
m2 d g 0 b zero w=1u l=2u
m3 d g 0 b long w=1u l=4u
vd d 0 0.05
vg g 0 1
vb b 0 -0.2
.op
