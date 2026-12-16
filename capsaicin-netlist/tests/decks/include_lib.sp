* Deck with an include and two library sections
.include lib/rc_section.sp
.lib lib/corners.sp fast
.lib lib/corners.sp slow
V1 in 0 1
X1 in fast rc r={rfast} c={cfast}
X2 in slow rc r={rslow} c={cslow}
Rload fast 0 10k
Rl2 slow 0 10k
.op
.end
