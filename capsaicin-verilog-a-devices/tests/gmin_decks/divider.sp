* A compiled capacitor and a linear capacitor leave each midpoint floating
* in DC. The biased divider checks charge sharing at startup. The ordinary
* RC at dc should also settle to its bias before the first time step.
v1 in 0 PWL(0 0 1n 0 2n 1 5n 1)
n1 in mid cap
c1 mid 0 1p
vbias bias 0 1
n2 bias biased cap
c2 biased 0 1p
r3 bias dc 1k
c3 dc 0 1p
.model cap smoke_capacitor c=1p leak=0
* Voltage tolerances in V. The oracle's fallback moves the biased
* midpoint by a few microvolts, the ramped one by less than a nanovolt,
* and the DC node by less than a microvolt.
* tolerance: v(mid)=1e-8
* tolerance: v(biased)=1e-5
* tolerance: v(dc)=1e-6
.control
set numdgt=15
tran 0.1n 5n
let record_mid_start = v(mid)[0]
let record_mid_stop = v(mid)[length(time)-1]
let record_biased_start = v(biased)[0]
let record_dc_start = v(dc)[0]
let stop_time = time[length(time)-1]
print record_mid_start record_mid_stop record_biased_start record_dc_start stop_time
quit
.endc
.end
