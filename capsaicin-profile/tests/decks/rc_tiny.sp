* Two-section RC ladder, 5 equations. Self-authored; the smallest deck that
* prints ngspice's accounting block. Its captured log is tests/fixtures/rc_tiny.log.
.title rc tiny
.options acct
V1 in 0 PULSE(0 5 1n 1n 1n 50n 100n)
R1 in n1 1k
C1 n1 0 1p
R2 n1 n2 1k
C2 n2 0 1p
.tran 1n 200n
.print tran v(in) v(n2)
.end
