* the smoke capacitor (capsaicin-verilog-a/tests/fixtures/smoke/capacitor.va) in
* transient: a piecewise-linear voltage source drives the oracle's built-in
* capacitor of 1 pF in parallel with a 1 GOhm resistor, which is the fixture's
* c = 1p and leak = 1n, from p to ground. The waveform is flat, ramps up to
* 1 V, is flat, ramps down and is flat again, so the current is C times the
* slope on each ramp, 1 mA, and V / R, 1 nA, on each plateau at 1 V.
* smoke_capacitor: c=1p leak=1n at 300.15 K
v1 p 0 PWL(0 0 1n 0 2n 1 3n 1 4n 0 5n 0)
c1 p 0 1p
r1 p 0 1g
.tran 0.1n 5n
* observe: v(p) i(v1)
