* Fractional counts and a disabled intrinsic partition on valid geometry.
* reltol: 2e-5
* observe: @m1[qg] @m1[cgg] @m2[qg] @m2[cgg] @m3[qg] @m3[cgg] @m4[qg] @m4[cgg] @m5[qg] @m5[cgg] @m6[qg] @m6[cgg]
.model enabled45 nmos level=54 version=4.5 paramchk=0
.model disabled45 nmos level=54 version=4.5 paramchk=0 xpart=-1 dlc=1e-7
m1 d g 0 b enabled45 w=1u l=1u nf=1.5 pd=1u ps=1u
m2 d g 0 b enabled45 w=1u l=1u m=0.5
m3 d g 0 b disabled45 w=1u l=1u
.model enabled46 nmos level=54 version=4.6 paramchk=0
.model disabled46 nmos level=54 version=4.6 paramchk=0 xpart=-1 dlc=1e-7
m4 d g 0 b enabled46 w=1u l=1u nf=1.5 pd=1u ps=1u
m5 d g 0 b enabled46 w=1u l=1u m=0.5
m6 d g 0 b disabled46 w=1u l=1u
vd d 0 0.05
vg g 0 1
vb b 0 -0.2
.op
