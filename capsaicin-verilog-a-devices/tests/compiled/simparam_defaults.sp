* Parameter defaults that read $simparam: the defaults, a value on the card
* for a and for c, and a call without a fallback, at 1 V.
* Each source current is negated to report the current into the module.
V1 p1 0 1.0
N1 p1 0 plain
V2 p2 0 1.0
N2 p2 0 carded_a
V3 p3 0 1.0
N3 p3 0 carded_c
V4 p4 0 1.0
N4 p4 0 required
.model plain simparam_defaults
.model carded_a simparam_defaults a=7e-3
.model carded_c simparam_defaults c=5e-3
.model required simparam_required
.options gmin=5e-6 tnom=40
.control
pre_osdi simparam_defaults.osdi
op
set numdgt=15
print -i(v1)
print -i(v2)
print -i(v3)
print -i(v4)
.endc
.end
