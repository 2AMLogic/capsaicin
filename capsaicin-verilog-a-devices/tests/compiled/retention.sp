* Retention paths: each instance current, then its conductance.
V0 p0 0 dc 0.3 ac 1
N0 p0 0 m0_0
.model m0_0 retention mode=0
V1 p1 0 dc 1.0 ac 1
N1 p1 0 m0_1
.model m0_1 retention mode=0
V2 p2 0 dc 2.5 ac 1
N2 p2 0 m0_2
.model m0_2 retention mode=0
V3 p3 0 dc 0.7 ac 1
N3 p3 0 m1_3
.model m1_3 retention mode=1
V4 p4 0 dc 1.0 ac 1
N4 p4 0 m1_4
.model m1_4 retention mode=1
V5 p5 0 dc 1.3 ac 1
N5 p5 0 m2_5
.model m2_5 retention mode=2
V6 p6 0 dc 0.9 ac 1
N6 p6 0 m5_6
.model m5_6 retention mode=5
V7 p7 0 dc 0.9 ac 1
N7 p7 0 m3_7
.model m3_7 retention mode=3
V8 p8 0 dc 0.9 ac 1
N8 p8 0 m4_8
.model m4_8 retention mode=4
.control
pre_osdi retention.osdi
set numdgt=15
op
print -i(v0)
print -i(v1)
print -i(v2)
print -i(v3)
print -i(v4)
print -i(v5)
print -i(v6)
print -i(v7)
print -i(v8)
ac lin 1 1 1
print real(-i(v0))
print real(-i(v1))
print real(-i(v2))
print real(-i(v3))
print real(-i(v4))
print real(-i(v5))
print real(-i(v6))
print real(-i(v7))
print real(-i(v8))
.endc
.end
