* Excess phase and bias-dependent forward diffusion charge
* SPDX-License-Identifier: MIT
* freq: 1e7 1e8 5e8
.options reltol=1e-9 abstol=1e-18 vntol=1e-12 gmin=1e-30
.model m1 npn(is=1e-15 bf=100 tf=1n ptf=0 xtf=0 vtf=2 itf=0.1m)
vc1a c1a 0 dc 1
vb1a b1a 0 dc 0.7 ac 1
q1a c1a b1a 0 m1
vc1b c1b 0 dc 1
vb1b b1b 0 dc 0.65 ac 1
q1b c1b b1b 0 m1
.model m2 npn(is=1e-15 bf=100 tf=1n ptf=20 xtf=0 vtf=2 itf=0.1m)
vc2a c2a 0 dc 1
vb2a b2a 0 dc 0.7 ac 1
q2a c2a b2a 0 m2
vc2b c2b 0 dc 1
vb2b b2b 0 dc 0.65 ac 1
q2b c2b b2b 0 m2
.model m3 npn(is=1e-15 bf=100 tf=1n ptf=0 xtf=10 vtf=2 itf=0.1m)
vc3a c3a 0 dc 1
vb3a b3a 0 dc 0.7 ac 1
q3a c3a b3a 0 m3
vc3b c3b 0 dc 1
vb3b b3b 0 dc 0.65 ac 1
q3b c3b b3b 0 m3
.model m4 npn(is=1e-15 bf=100 tf=1n ptf=20 xtf=10 vtf=2 itf=0.1m)
vc4a c4a 0 dc 1
vb4a b4a 0 dc 0.7 ac 1
q4a c4a b4a 0 m4
vc4b c4b 0 dc 1
vb4b b4b 0 dc 0.65 ac 1
q4b c4b b4b 0 m4
* Zero delay with a nonzero angle and no forward transit time.
.model no_tf npn(is=1e-15 bf=100 tf=0 ptf=20)
vc5 c5 0 dc 1
vb5 b5 0 dc 0.7 ac 1
q5 c5 b5 0 no_tf
.end
