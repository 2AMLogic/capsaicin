* Transient with no .print, .plot, .fourier or .measure line: batch mode
* refuses to run it ("no simulations run!") unless a rawfile is requested.
.title rc tran only
.options acct
V1 in 0 PULSE(0 5 1n 1n 1n 50n 100n)
R1 in n1 1k
C1 n1 0 1p
.tran 1n 200n
.end
