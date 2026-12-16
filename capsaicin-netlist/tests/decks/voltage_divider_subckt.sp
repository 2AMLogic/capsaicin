* Parameterized divider built from nested subcircuits
.param vdd={3.3}
V1 vdd 0 {vdd}
X1 vdd out 0 divider top={10k} bottom={20k}
Rload out 0 1meg
.subckt divider up down out params: top=1k bottom=1k
X1 up mid 0 half r={top}
X2 mid down 0 half r={bottom}
.subckt half a b 0 params: r=1k
R1 a b {r}
.ends half
.ends divider
.op
.end
