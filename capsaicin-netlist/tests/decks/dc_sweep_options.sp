* DC sweep with options, globals and initial conditions
.option reltol=1e-4 abstol=1n nopage
.temp 27
.global gnd
.param vstart={-5}
V1 1 0 {vstart}
R1 1 2 1k tc=0.001 tc2=0.0001 m=2
C1 2 0 1u ic=1m temp=0 dtemp=10
L1 2 gnd 1m
R2 2 0 1k ac=2
.dc V1 -5 5 0.5
.ic v(1)={vstart} v(2)=0
.nodeset v(2)=1
.end
