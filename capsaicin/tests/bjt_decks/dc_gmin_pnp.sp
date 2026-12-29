* pnp: the placement of gmin
* SPDX-License-Identifier: MIT
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.options gmin=1e-6
.model full pnp(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05)
.model plain pnp(is=1e-16 bf=100)
.model early pnp(is=2e-16 bf=80 vaf=50 var=12 ikf=2e-3 rb=300 rbm=30 rc=40 re=1.5)
.model lateral pnp(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05 subs=-1)
.model vertical pnp(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05 subs=1)
vc1 c1 0 dc -2
vb1 b1 0 dc 1
vs1 s1 0 dc 1
q1 c1 b1 0 s1 full
vc2 c2 0 dc -0.3
vb2 b2 0 dc -0.7
vs2 s2 0 dc -0.4
q2 c2 b2 0 s2 full
vc3 c3 0 dc 2
vb3 b3 0 dc 1
vs3 s3 0 dc 0
q3 c3 b3 0 s3 full
.end
