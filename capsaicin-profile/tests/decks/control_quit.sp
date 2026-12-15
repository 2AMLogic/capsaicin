* The control block quits ngspice before any accounting can be printed.
.title rc control quit
V1 in 0 PULSE(0 5 1n 1n 1n 50n 100n)
R1 in n1 1k
C1 n1 0 1p
.tran 1n 200n
.control
run
quit
.endc
.end
