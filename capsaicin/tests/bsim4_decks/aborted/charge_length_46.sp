* Invalid dlc on a single instance.
* refuse: effective channel length
.model card nmos level=54 version=4.6 paramchk=0 xpart=-1 dlc=6e-7
m1 d g 0 b card w=1u l=1u
vd d 0 0.05
vg g 0 1
vb b 0 -0.2
.op
* observe: @m1[qg]
