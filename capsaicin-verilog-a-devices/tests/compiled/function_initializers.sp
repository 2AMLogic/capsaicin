* Formal input initializers and the lifetime of initialized function locals.
* ngspice 47 with OpenVAF-r v24.0.2mob: 0.5, 2 and 7 A into the devices.
* Capsaicin starts k at 3 for each call and gives 0.5, 2 and 6 A.
Vid id 0 0.5
Vone one 0 0.5
Vtwo two 0 0.5
Nid id 0 supplied
None one 0 single_call
Ntwo two 0 two_calls
.model supplied formal_initializer
.model single_call local_lifetime calls=1
.model two_calls local_lifetime calls=2
.control
pre_osdi function_initializers.osdi
op
set numdgt=15
print -i(vid)
print -i(vone)
print -i(vtwo)
.endc
.end
