* At 2 V and zero gmin the instances draw 2 mA, or 4 mA after the two voltage updates.
Vmix0 mix0 0 2
Vmix1 mix1 0 2
Vloop0 loop0 0 2
Vloop1 loop1 0 2
Vthermal thermal 0 2
Vcount0 count0 0 2
Vcount2 count2 0 2
Vdiscard discarded 0 2
Vcarry0 carry0 0 2
Vcarry2 carry2 0 2
Nmix0 mix0 0 mixed_off
Nmix1 mix1 0 mixed_on
Nloop0 loop0 0 loop_off
Nloop1 loop1 0 loop_on
Nthermal thermal 0 thermal_model
Ncount0 count0 0 count_off
Ncount2 count2 0 count_on
Ndiscard discarded 0 discarded_model
Ncarry0 carry0 0 carry_off
Ncarry2 carry2 0 carry_on
Vsum sum 0 2
Vbody0 body0 0 2
Vbody1 body1 0 2
Nsum sum 0 sum_model
Nbody0 body0 0 body_off
Nbody1 body1 0 body_on
.model sum_model discarded_sum
.model body_off body_only (en=0)
.model body_on body_only (en=1)
.model mixed_off mixed_check (en=0)
.model mixed_on mixed_check (en=1)
.model loop_off loop_check (en=0)
.model loop_on loop_check (en=1)
.model thermal_model thermal_probe
.model count_off count_check (count=0)
.model count_on count_check (count=2)
.model discarded_model discarded_loop_read
.model carry_off carried_probe (count=0)
.model carry_on carried_probe (count=2)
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
print -i(vcount0)
print -i(vcount2)
print -i(vdiscard)
print -i(vcarry0)
print -i(vcarry2)
print -i(vsum)
print -i(vbody0)
print -i(vbody1)
.endc
.end
