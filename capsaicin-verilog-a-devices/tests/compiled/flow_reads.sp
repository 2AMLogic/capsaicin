* Branch reads before, between and after contributions with mult=1 and 3.
* Each source current is negated to report the current into its terminal.
Vearly1 early1 0 0
Vmiddle1 middle1 0 0
Vlate1 late1 0 0
Vearly3 early3 0 0
Vmiddle3 middle3 0 0
Vlate3 late3 0 0
Vq q 0 1
N1 early1 middle1 late1 q read_model mult=1
N3 early3 middle3 late3 q read_model mult=3
.model read_model flow_reads
.control
pre_osdi flow_reads.osdi
op
set numdgt=15
print -i(vearly1)
print -i(vmiddle1)
print -i(vlate1)
print -i(vearly3)
print -i(vmiddle3)
print -i(vlate3)
.endc
.end
