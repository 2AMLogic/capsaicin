* The same operating point and DC sweep, with a .print that names an
* analysis that did not run: a broken deck, not an output-free one
Vdd vdd 0 5
R1 vdd out 10k
R2 out 0 10k
Vsw sw 0 0
R3 sw out 2k
.dc Vsw 0 5 0.5
.op
.print dc v(missing)
.end
