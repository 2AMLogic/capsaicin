* Coupled inductors (linear K)
.param l1={10m} l2={10m} k={0.9}
V1 1 0 DC 0 SIN(0 1 1meg)
L1 1 0 {l1}
L2 2 0 {l2}
R2 2 0 50
K1 L1 L2 {k}
.ac lin 5 100k 1meg
.end
