* the smoke resistor (capsaicin-verilog-a/tests/fixtures/smoke/resistor.va) at
* 77 C with tc1 = 0.01: two in series from 5 V, of 1k and 2.5k at the nominal
* temperature, count = 1. The fixture applies tc1 relative to 273.15 K; the
* oracle's resistor model applies it relative to tnom, which it takes in
* degrees Celsius, so tnom=0 is the same nominal temperature.
* smoke_resistor: r=1k tc1=0.01 count=1 at 350.15 K, r=2.5k tc1=0.01 count=1 at 350.15 K
v1 in 0 5
r1 in a 1k rm
r2 a 0 2.5k rm
.model rm r(tc1=0.01 tnom=0)
.temp 77
.op
* observe: a i(v1)
