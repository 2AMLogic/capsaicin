* pnp: capacitance at 125 C
* SPDX-License-Identifier: MIT
* freq: 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12 gmin=1e-30
.temp 125
.model tlevc0 pnp(is=2e-16 bf=120 vaf=60 var=18 ikf=4e-3 ise=8e-15 ne=1.6 br=4 isc=3e-15 nc=1.3 rb=120 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 fc=0.5 tf=8e-11 xtf=4 vtf=3 itf=6e-3 tr=5e-9 tnom=25 ttf1=2e-3 ttf2=1e-6 ttr1=1e-3 ttr2=1e-6 titf1=1e-3 titf2=1e-6 tmje1=1e-3 tmje2=1e-6 tmjc1=-1e-3 tmjc2=1e-6 tmjs1=5e-4 tmjs2=1e-6)
.model tlevc1 pnp(is=2e-16 bf=120 vaf=60 var=18 ikf=4e-3 ise=8e-15 ne=1.6 br=4 isc=3e-15 nc=1.3 rb=120 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 fc=0.5 tf=8e-11 xtf=4 vtf=3 itf=6e-3 tr=5e-9 tnom=25 tlevc=1 cte=1e-3 ctc=2.8e-3 cts=5e-4 tvje=2e-3 tvjc=2.4e-3 tvjs=1e-3)
.model lateral pnp(is=2e-16 bf=120 vaf=60 var=18 ikf=4e-3 ise=8e-15 ne=1.6 br=4 isc=3e-15 nc=1.3 rb=120 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 fc=0.5 tf=8e-11 xtf=4 vtf=3 itf=6e-3 tr=5e-9 tnom=25 subs=-1)
.model vertical pnp(is=2e-16 bf=120 vaf=60 var=18 ikf=4e-3 ise=8e-15 ne=1.6 br=4 isc=3e-15 nc=1.3 rb=120 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 fc=0.5 tf=8e-11 xtf=4 vtf=3 itf=6e-3 tr=5e-9 tnom=25 subs=1)
vc1 c1 0 dc -2 ac 1
vb1 b1 0 dc -0.75 ac 0
vs1 s1 0 dc -1.75 ac 0
q1 c1 b1 0 s1 tlevc0
vc2 c2 0 dc -2 ac 0
vb2 b2 0 dc -0.75 ac 1
vs2 s2 0 dc -1.75 ac 0
q2 c2 b2 0 s2 tlevc0
vc3 c3 0 dc -2 ac 0
vb3 b3 0 dc -0.75 ac 0
vs3 s3 0 dc -1.75 ac 1
q3 c3 b3 0 s3 tlevc0
vc4 c4 0 dc -0.1 ac 1
vb4 b4 0 dc -0.8 ac 0
vs4 s4 0 dc -1.8 ac 0
q4 c4 b4 0 s4 tlevc0
vc5 c5 0 dc -0.1 ac 0
vb5 b5 0 dc -0.8 ac 1
vs5 s5 0 dc -1.8 ac 0
q5 c5 b5 0 s5 tlevc0
vc6 c6 0 dc -0.1 ac 0
vb6 b6 0 dc -0.8 ac 0
vs6 s6 0 dc -1.8 ac 1
q6 c6 b6 0 s6 tlevc0
vc7 c7 0 dc -2 ac 1
vb7 b7 0 dc -0.75 ac 0
vs7 s7 0 dc -1.75 ac 0
q7 c7 b7 0 s7 tlevc1
vc8 c8 0 dc -2 ac 0
vb8 b8 0 dc -0.75 ac 1
vs8 s8 0 dc -1.75 ac 0
q8 c8 b8 0 s8 tlevc1
vc9 c9 0 dc -2 ac 0
vb9 b9 0 dc -0.75 ac 0
vs9 s9 0 dc -1.75 ac 1
q9 c9 b9 0 s9 tlevc1
vc10 c10 0 dc -0.1 ac 1
vb10 b10 0 dc -0.8 ac 0
vs10 s10 0 dc -1.8 ac 0
q10 c10 b10 0 s10 tlevc1
vc11 c11 0 dc -0.1 ac 0
vb11 b11 0 dc -0.8 ac 1
vs11 s11 0 dc -1.8 ac 0
q11 c11 b11 0 s11 tlevc1
vc12 c12 0 dc -0.1 ac 0
vb12 b12 0 dc -0.8 ac 0
vs12 s12 0 dc -1.8 ac 1
q12 c12 b12 0 s12 tlevc1
vc13 c13 0 dc -2 ac 1
vb13 b13 0 dc -0.75 ac 0
vs13 s13 0 dc -1.75 ac 0
q13 c13 b13 0 s13 lateral
vc14 c14 0 dc -2 ac 0
vb14 b14 0 dc -0.75 ac 1
vs14 s14 0 dc -1.75 ac 0
q14 c14 b14 0 s14 lateral
vc15 c15 0 dc -2 ac 0
vb15 b15 0 dc -0.75 ac 0
vs15 s15 0 dc -1.75 ac 1
q15 c15 b15 0 s15 lateral
vc16 c16 0 dc -0.1 ac 1
vb16 b16 0 dc -0.8 ac 0
vs16 s16 0 dc -1.8 ac 0
q16 c16 b16 0 s16 lateral
vc17 c17 0 dc -0.1 ac 0
vb17 b17 0 dc -0.8 ac 1
vs17 s17 0 dc -1.8 ac 0
q17 c17 b17 0 s17 lateral
vc18 c18 0 dc -0.1 ac 0
vb18 b18 0 dc -0.8 ac 0
vs18 s18 0 dc -1.8 ac 1
q18 c18 b18 0 s18 lateral
vc19 c19 0 dc -2 ac 1
vb19 b19 0 dc -0.75 ac 0
vs19 s19 0 dc 1 ac 0
q19 c19 b19 0 s19 vertical
vc20 c20 0 dc -2 ac 0
vb20 b20 0 dc -0.75 ac 1
vs20 s20 0 dc 1 ac 0
q20 c20 b20 0 s20 vertical
vc21 c21 0 dc -2 ac 0
vb21 b21 0 dc -0.75 ac 0
vs21 s21 0 dc 1 ac 1
q21 c21 b21 0 s21 vertical
vc22 c22 0 dc -0.1 ac 1
vb22 b22 0 dc -0.8 ac 0
vs22 s22 0 dc 1 ac 0
q22 c22 b22 0 s22 vertical
vc23 c23 0 dc -0.1 ac 0
vb23 b23 0 dc -0.8 ac 1
vs23 s23 0 dc 1 ac 0
q23 c23 b23 0 s23 vertical
vc24 c24 0 dc -0.1 ac 0
vb24 b24 0 dc -0.8 ac 0
vs24 s24 0 dc 1 ac 1
q24 c24 b24 0 s24 vertical
.end
