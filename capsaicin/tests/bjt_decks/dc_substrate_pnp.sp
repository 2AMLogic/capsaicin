* pnp: substrate junction, vertical and lateral, sizes
* SPDX-License-Identifier: MIT
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.model full pnp(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05)
.model plain pnp(is=1e-16 bf=100)
.model early pnp(is=2e-16 bf=80 vaf=50 var=12 ikf=2e-3 rb=300 rbm=30 rc=40 re=1.5)
.model lateral pnp(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05 subs=-1)
.model vertical pnp(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05 subs=1)
vc1 c1 0 dc -1
vb1 b1 0 dc -0.7
vs1 s1 0 dc 3
q1 c1 b1 0 s1 full
vc2 c2 0 dc -1
vb2 b2 0 dc -0.7
vs2 s2 0 dc 0
q2 c2 b2 0 s2 full
vc3 c3 0 dc -1
vb3 b3 0 dc -0.7
vs3 s3 0 dc -0.5
q3 c3 b3 0 s3 full
vc4 c4 0 dc -1
vb4 b4 0 dc -0.7
vs4 s4 0 dc -0.9
q4 c4 b4 0 s4 full
vc5 c5 0 dc -1
vb5 b5 0 dc -0.7
vs5 s5 0 dc -1.2
q5 c5 b5 0 s5 full
vc6 c6 0 dc -1
vb6 b6 0 dc -0.7
vs6 s6 0 dc -1.7
q6 c6 b6 0 s6 full
vc7 c7 0 dc -1
vb7 b7 0 dc -0.7
vs7 s7 0 dc 3
q7 c7 b7 0 s7 lateral
vc8 c8 0 dc -1
vb8 b8 0 dc -0.7
vs8 s8 0 dc 0
q8 c8 b8 0 s8 lateral
vc9 c9 0 dc -1
vb9 b9 0 dc -0.7
vs9 s9 0 dc -0.5
q9 c9 b9 0 s9 lateral
vc10 c10 0 dc -1
vb10 b10 0 dc -0.7
vs10 s10 0 dc -0.9
q10 c10 b10 0 s10 lateral
vc11 c11 0 dc -1
vb11 b11 0 dc -0.7
vs11 s11 0 dc -1.2
q11 c11 b11 0 s11 lateral
vc12 c12 0 dc -1
vb12 b12 0 dc -0.7
vs12 s12 0 dc -1.7
q12 c12 b12 0 s12 lateral
vc13 c13 0 dc -1
vb13 b13 0 dc -0.7
vs13 s13 0 dc 3
q13 c13 b13 0 s13 vertical
vc14 c14 0 dc -1
vb14 b14 0 dc -0.7
vs14 s14 0 dc 0
q14 c14 b14 0 s14 vertical
vc15 c15 0 dc -1
vb15 b15 0 dc -0.7
vs15 s15 0 dc -0.5
q15 c15 b15 0 s15 vertical
vc16 c16 0 dc -1
vb16 b16 0 dc -0.7
vs16 s16 0 dc -0.9
q16 c16 b16 0 s16 vertical
vc17 c17 0 dc -1
vb17 b17 0 dc -0.7
vs17 s17 0 dc -1.2
q17 c17 b17 0 s17 vertical
vc18 c18 0 dc -1
vb18 b18 0 dc -0.7
vs18 s18 0 dc -1.7
q18 c18 b18 0 s18 vertical
vc19 c19 0 dc -1
vb19 b19 0 dc -0.75
vs19 s19 0 dc -1.7
q19 c19 b19 0 s19 lateral area=3
vc20 c20 0 dc -1
vb20 b20 0 dc -0.75
vs20 s20 0 dc -1.7
q20 c20 b20 0 s20 lateral m=4
vc21 c21 0 dc -1
vb21 b21 0 dc -0.75
vs21 s21 0 dc -1.7
q21 c21 b21 0 s21 lateral area=2 areab=5 areac=7
vc22 c22 0 dc -1
vb22 b22 0 dc -0.75
vs22 s22 0 dc -1.7
q22 c22 b22 0 s22 lateral area=2.5 m=3
vc23 c23 0 dc -1
vb23 b23 0 dc -0.75
vs23 s23 0 dc -1.7
q23 c23 b23 0 s23 vertical area=3
vc24 c24 0 dc -1
vb24 b24 0 dc -0.75
vs24 s24 0 dc -1.7
q24 c24 b24 0 s24 vertical m=4
vc25 c25 0 dc -1
vb25 b25 0 dc -0.75
vs25 s25 0 dc -1.7
q25 c25 b25 0 s25 vertical area=2 areab=5 areac=7
vc26 c26 0 dc -1
vb26 b26 0 dc -0.75
vs26 s26 0 dc -1.7
q26 c26 b26 0 s26 vertical area=2.5 m=3
vc27 c27 0 dc 0.4
vb27 b27 0 dc -0.75
vs27 s27 0 dc -1.2
q27 c27 b27 0 s27 full area=2 areab=5 areac=7
vc28 c28 0 dc 0.4
vb28 b28 0 dc -0.75
vs28 s28 0 dc -1.2
q28 c28 b28 0 s28 lateral area=2 areab=5 areac=7
.end
