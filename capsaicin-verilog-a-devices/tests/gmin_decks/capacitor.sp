* the smoke capacitor (capsaicin-verilog-a/tests/fixtures/smoke/capacitor.va),
* compiled by openvaf-r for the oracle, with no leak and held at 1 V, beside a
* built-in diode reverse-biased by 1 V whose saturation current is far below
* the oracle's default gmin of 1e-12 S. The oracle adds gmin across the
* junction of its diode (i(v2)) and none across the compiled model's branch
* (i(v1)).
v1 p 0 1
n1 p 0 cap
v2 q 0 1
d1 0 q tiny
.model cap smoke_capacitor c=1p leak=0
.model tiny d is=1e-30
* tolerance: abstol=1e-15
.control
set numdgt=15
op
let record_op_cap_current = abs(i(v1))
let record_op_diode_current = abs(i(v2))
print record_op_cap_current record_op_diode_current
tran 0.1n 5n
let record_tran_cap_current = vecmax(abs(i(v1)))
let record_tran_diode_current = vecmax(abs(i(v2)))
let stop_time = time[length(time)-1]
print record_tran_cap_current record_tran_diode_current stop_time
quit
.endc
.end
