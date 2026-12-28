* At 2 V and zero gmin each model draws 2 mA, with either setting of en.
Vmix0 mix0 0 2
Vmix1 mix1 0 2
Vloop0 loop0 0 2
Vloop1 loop1 0 2
Vthermal thermal 0 2
Nmix0 mix0 0 mixed_off
Nmix1 mix1 0 mixed_on
Nloop0 loop0 0 loop_off
Nloop1 loop1 0 loop_on
Nthermal thermal 0 thermal_model
.model mixed_off mixed_check (en=0)
.model mixed_on mixed_check (en=1)
.model loop_off loop_check (en=0)
.model loop_on loop_check (en=1)
.model thermal_model thermal_probe
.options gmin=0
.control
pre_osdi probe_guards.osdi
op
set numdgt=15
print -i(vmix0)
print -i(vmix1)
print -i(vloop0)
print -i(vloop1)
print -i(vthermal)
.endc
.end
