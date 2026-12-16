* Operating point and a DC sweep that nothing prints: batch mode without
* a raw file runs the operating point alone and exits 1
Vdd vdd 0 5
R1 vdd out 10k
R2 out 0 10k
Vsw sw 0 0
R3 sw out 2k
.dc Vsw 0 5 0.5
.op
.end
