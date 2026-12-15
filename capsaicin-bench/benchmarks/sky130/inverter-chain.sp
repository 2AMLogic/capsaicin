* sky130 inverter chain: 33 gates, each driving the next through a 10 fF
* load, and a pulse that flips the chain twice. The circuit of the sweep
* benchmark whose analysis is worth measuring on its own: 66 BSIM4 devices
* and about 70 unknowns, run for 40 ns. Hooks: the .lib section (the
* corner), the temperature and vdd. Each variant reports the delay from
* the input to the last stage for both edges and the last stage's levels.
* To run it on its own, put sky130A beside it (a symbolic link is fine).
.lib sky130A/libs.tech/ngspice/sky130.lib.spice tt
.temp 27
.param vdd=1.8
VDD vdd 0 {vdd}
VIN in 0 PULSE(0 {vdd} 200p 100p 100p 12n 24n)
X1 n1 in vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X34 n1 in 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C1 n1 0 10f
X2 n2 n1 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X35 n2 n1 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C2 n2 0 10f
X3 n3 n2 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X36 n3 n2 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C3 n3 0 10f
X4 n4 n3 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X37 n4 n3 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C4 n4 0 10f
X5 n5 n4 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X38 n5 n4 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C5 n5 0 10f
X6 n6 n5 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X39 n6 n5 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C6 n6 0 10f
X7 n7 n6 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X40 n7 n6 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C7 n7 0 10f
X8 n8 n7 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X41 n8 n7 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C8 n8 0 10f
X9 n9 n8 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X42 n9 n8 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C9 n9 0 10f
X10 n10 n9 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X43 n10 n9 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C10 n10 0 10f
X11 n11 n10 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X44 n11 n10 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C11 n11 0 10f
X12 n12 n11 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X45 n12 n11 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C12 n12 0 10f
X13 n13 n12 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X46 n13 n12 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C13 n13 0 10f
X14 n14 n13 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X47 n14 n13 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C14 n14 0 10f
X15 n15 n14 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X48 n15 n14 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C15 n15 0 10f
X16 n16 n15 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X49 n16 n15 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C16 n16 0 10f
X17 n17 n16 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X50 n17 n16 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C17 n17 0 10f
X18 n18 n17 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X51 n18 n17 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C18 n18 0 10f
X19 n19 n18 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X52 n19 n18 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C19 n19 0 10f
X20 n20 n19 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X53 n20 n19 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C20 n20 0 10f
X21 n21 n20 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X54 n21 n20 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C21 n21 0 10f
X22 n22 n21 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X55 n22 n21 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C22 n22 0 10f
X23 n23 n22 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X56 n23 n22 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C23 n23 0 10f
X24 n24 n23 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X57 n24 n23 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C24 n24 0 10f
X25 n25 n24 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X58 n25 n24 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C25 n25 0 10f
X26 n26 n25 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X59 n26 n25 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C26 n26 0 10f
X27 n27 n26 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X60 n27 n26 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C27 n27 0 10f
X28 n28 n27 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X61 n28 n27 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C28 n28 0 10f
X29 n29 n28 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X62 n29 n28 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C29 n29 0 10f
X30 n30 n29 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X63 n30 n29 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C30 n30 0 10f
X31 n31 n30 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X64 n31 n30 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C31 n31 0 10f
X32 n32 n31 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X65 n32 n31 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C32 n32 0 10f
X33 out n32 vdd vdd sky130_fd_pr__pfet_01v8 w=1.0 l=0.15
X66 out n32 0 0 sky130_fd_pr__nfet_01v8 w=0.5 l=0.15
C33 out 0 10f
.tran 20p 40n
.meas tran vlow FIND v(out) AT=9n
.meas tran vhigh FIND v(out) AT=21n
.meas tran td_fall TRIG v(in) VAL=0.9 RISE=1 TARG v(out) VAL=0.9 FALL=1
.meas tran td_rise TRIG v(in) VAL=0.9 FALL=1 TARG v(out) VAL=0.9 RISE=1
.end
