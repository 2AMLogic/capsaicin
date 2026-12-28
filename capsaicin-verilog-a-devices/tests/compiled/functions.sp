* Analog functions at five biases, one in each arm of the clamp or more.
* Each source current is negated to report the current into the module.
V1 p1 0 3.0
N1 p1 0 called_model
V2 p2 0 1.5
N2 p2 0 called_model
V3 p3 0 0.3
N3 p3 0 called_model
V4 p4 0 -1.5
N4 p4 0 called_model
V5 p5 0 -3.0
N5 p5 0 called_model
.model called_model called
.control
pre_osdi functions.osdi
op
set numdgt=15
print -i(v1)
print -i(v2)
print -i(v3)
print -i(v4)
print -i(v5)
.endc
.end
