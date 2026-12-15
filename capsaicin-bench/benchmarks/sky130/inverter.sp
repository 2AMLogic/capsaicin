* sky130 inverter: one gate, its load, and a pulse that flips it twice.
* The circuit of the sweep benchmark with the smallest analysis, so that what
* a variant spends on start-up and on reading the library is most of its time.
* Hooks: the .lib section (the corner), the temperature and vdd. Each variant
* reports its output levels and its two propagation delays.
* To run it on its own, put sky130A beside it (a symbolic link is fine).
.lib sky130A/libs.tech/ngspice/sky130.lib.spice tt
.temp 27
.param vdd=1.8
VDD vdd 0 {vdd}
VIN in 0 PULSE(0 {vdd} 200p 100p 100p 2n 4n)
X1 out in vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X2 out in 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C1 out 0 5f
.tran 10p 8n
.meas tran vlow FIND v(out) AT=1n
.meas tran vhigh FIND v(out) AT=3n
.meas tran tpd_fall TRIG v(in) VAL=0.9 RISE=1 TARG v(out) VAL=0.9 FALL=1
.meas tran tpd_rise TRIG v(in) VAL=0.9 FALL=1 TARG v(out) VAL=0.9 RISE=1
.end
