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
