Global supply
.global vdd
Vrail vdd 0 3
Vdrive in 0 5
.subckt divider vdd out
R1 vdd out 1k
R2 out 0 1k
.ends
X1 in out divider
.save v(out)
.op
.end
