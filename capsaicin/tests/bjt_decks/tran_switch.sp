* a saturating switching transient of an npn and a pnp inverter
* SPDX-License-Identifier: MIT
.options reltol=1e-5 abstol=1e-13 vntol=1e-7
.tran 0.05n 60n 0 0.05n
.model n npn(is=2e-16 bf=120 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 rb=120 rbm=20 irb=2e-4 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 tf=8e-11 xtf=4 vtf=3 itf=6e-3 tr=5e-9)
.model p pnp(is=2e-16 bf=120 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 rb=120 rbm=20 irb=2e-4 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 tf=8e-11 xtf=4 vtf=3 itf=6e-3 tr=5e-9)
vcc vcc 0 dc 5
vin in 0 dc 0 pulse(0 5 2n 1n 1n 20n)
r1 in bn 10k
r2 vcc cn 1k
c1 cn 0 100f
q1 cn bn 0 0 n
r3 in bp 10k
r4 cp 0 1k
c2 cp 0 100f
q2 cp bp vcc 0 p area=2
.end
