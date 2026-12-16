* RC low-pass filter driven by a pulse
V1 in 0 PULSE(0 5 0 1n 1n 5u 10u)
R1 in out 1k
C1 out 0 1n
.tran 10n 20u 0 10n uic
.end
