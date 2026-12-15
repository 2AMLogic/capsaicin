* Every source waveform and the DC/AC forms
V1 1 0 5
V2 2 0 DC -2.5 AC 1
V3 3 0 DC 0 AC 2 90
V4 4 0 0 AC 1 0 PULSE(0 5 1u 2u 3u 10u 20u)
V5 5 0 SIN(0 1 1k 1m 10 45)
V6 6 0 SINE(0 2 2k)
I1 0 7 DC 1m
I2 0 8 AC 1m 45
I3 0 9 PWL(0 0 1m 1 2m 0 3m 1)
I4 0 10 EXP(0 1 1m 500u 5m 1m)
R7 7 0 1k
R8 8 0 1k
R9 9 0 1k
R10 10 0 1k
R1 1 0 1k
R2 2 0 1k
R3 3 0 1k
R4 4 0 1k
R5 5 0 1k
R6 6 0 1k
.tran 1u 100u
.end
