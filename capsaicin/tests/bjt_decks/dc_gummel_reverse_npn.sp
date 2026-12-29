* npn: reverse Gummel curves
* SPDX-License-Identifier: MIT
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.model full npn(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05)
.model plain npn(is=1e-16 bf=100)
.model early npn(is=2e-16 bf=80 vaf=50 var=12 ikf=2e-3 rb=300 rbm=30 rc=40 re=1.5)
.model lateral npn(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05 subs=-1)
.model vertical npn(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05 subs=1)
vc1 c1 0 dc -0.2
vb1 b1 0 dc 0
vs1 s1 0 dc 0
q1 c1 b1 0 s1 full
vc2 c2 0 dc -0.4
vb2 b2 0 dc 0
vs2 s2 0 dc 0
q2 c2 b2 0 s2 full
vc3 c3 0 dc -0.55
vb3 b3 0 dc 0
vs3 s3 0 dc 0
q3 c3 b3 0 s3 full
vc4 c4 0 dc -0.65
vb4 b4 0 dc 0
vs4 s4 0 dc 0
q4 c4 b4 0 s4 full
vc5 c5 0 dc -0.75
vb5 b5 0 dc 0
vs5 s5 0 dc 0
q5 c5 b5 0 s5 full
vc6 c6 0 dc -0.85
vb6 b6 0 dc 0
vs6 s6 0 dc 0
q6 c6 b6 0 s6 full
vc7 c7 0 dc -0.95
vb7 b7 0 dc 0
vs7 s7 0 dc 0
q7 c7 b7 0 s7 full
vc8 c8 0 dc -1.1
vb8 b8 0 dc 0
vs8 s8 0 dc 0
q8 c8 b8 0 s8 full
vc9 c9 0 dc -0.2
vb9 b9 0 dc 0
vs9 s9 0 dc 0
q9 c9 b9 0 s9 plain
vc10 c10 0 dc -0.4
vb10 b10 0 dc 0
vs10 s10 0 dc 0
q10 c10 b10 0 s10 plain
vc11 c11 0 dc -0.55
vb11 b11 0 dc 0
vs11 s11 0 dc 0
q11 c11 b11 0 s11 plain
vc12 c12 0 dc -0.65
vb12 b12 0 dc 0
vs12 s12 0 dc 0
q12 c12 b12 0 s12 plain
vc13 c13 0 dc -0.75
vb13 b13 0 dc 0
vs13 s13 0 dc 0
q13 c13 b13 0 s13 plain
vc14 c14 0 dc -0.85
vb14 b14 0 dc 0
vs14 s14 0 dc 0
q14 c14 b14 0 s14 plain
vc15 c15 0 dc -0.95
vb15 b15 0 dc 0
vs15 s15 0 dc 0
q15 c15 b15 0 s15 plain
vc16 c16 0 dc -1.1
vb16 b16 0 dc 0
vs16 s16 0 dc 0
q16 c16 b16 0 s16 plain
.end
