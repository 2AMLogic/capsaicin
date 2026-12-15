* RC ladder, 20 sections (23 equations), driven by a 1 MHz pulse.
* Self-authored profiling deck for capsaicin-profile. The fine step and long
* stop time make it output-heavy: the .print table has about 100000 rows.
.title rc ladder 20
V1 in 0 PULSE(0 5 10n 5n 5n 200n 400n)
R1 in n1 1k
C1 n1 0 1p
R2 n1 n2 1k
C2 n2 0 1p
R3 n2 n3 1k
C3 n3 0 1p
R4 n3 n4 1k
C4 n4 0 1p
R5 n4 n5 1k
C5 n5 0 1p
R6 n5 n6 1k
C6 n6 0 1p
R7 n6 n7 1k
C7 n7 0 1p
R8 n7 n8 1k
C8 n8 0 1p
R9 n8 n9 1k
C9 n9 0 1p
R10 n9 n10 1k
C10 n10 0 1p
R11 n10 n11 1k
C11 n11 0 1p
R12 n11 n12 1k
C12 n12 0 1p
R13 n12 n13 1k
C13 n13 0 1p
R14 n13 n14 1k
C14 n14 0 1p
R15 n14 n15 1k
C15 n15 0 1p
R16 n15 n16 1k
C16 n16 0 1p
R17 n16 n17 1k
C17 n17 0 1p
R18 n17 n18 1k
C18 n18 0 1p
R19 n18 n19 1k
C19 n19 0 1p
R20 n19 n20 1k
C20 n20 0 1p
.tran 5n 400u
.print tran v(n20)
.end
