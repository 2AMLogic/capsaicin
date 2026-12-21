* Model setup in expanded library calls at Vds=3 V, Vgs=1.5 V, Vbs=0.
* xp shares one local card at two sizes. x1 and x10 each own their local
* card, while xg1 and xg2 share a global card across calls. xn has a pair
* of prefix-related local cards. xnested has two separately scoped nested calls.
* xb selects two separate bins in one call. Only an established checked size may clamp a2.
* reltol: 2e-4
.lib "$CAPSAICIN_PDK_A2_GATE/a2_gate_library.lib" tt
.temp 27
vd d 0 3.0
vg g 0 1.5
xp d g 0 0 pair
x1 d g 0 0 one l=0.15u
x10 d g 0 0 one l=0.20u
xg1 d g 0 0 global_one l=0.15u
xg2 d g 0 0 global_one l=0.20u
xn d g 0 0 prefixed
xnested d g 0 0 nested
xb d g 0 0 binned
* observe: @m.xp.m1[id] @m.xp.m1[vdsat] @m.xp.m2[id] @m.xp.m2[vdsat] @m.x1.m1[id] @m.x1.m1[vdsat] @m.x10.m1[id] @m.x10.m1[vdsat] @m.xg1.m1[id] @m.xg1.m1[vdsat] @m.xg2.m1[id] @m.xg2.m1[vdsat] @m.xn.m1[id] @m.xn.m1[vdsat] @m.xn.m2[id] @m.xn.m2[vdsat] @m.xnested.x1.m1[id] @m.xnested.x1.m1[vdsat] @m.xnested.x10.m1[id] @m.xnested.x10.m1[vdsat] @m.xb.m1[id] @m.xb.m1[vdsat] @m.xb.m2[id] @m.xb.m2[vdsat]
.op
