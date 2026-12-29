* pnp: temperature scaling at -40 C
* SPDX-License-Identifier: MIT
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.temp -40
.model std pnp(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05 xtb=1.5 xti=3.5 eg=1.17 tnom=25)
.model coeff pnp(is=2e-16 bf=120 nf=1.02 vaf=60 ikf=4e-3 ise=8e-15 ne=1.6 br=4 nr=1.01 var=18 ikr=2e-3 isc=3e-15 nc=1.3 nkf=0.55 rb=250 rbm=40 irb=2e-4 re=2 rc=25 iss=5e-16 ns=1.05 xtb=1.5 xti=3.5 eg=1.17 tnom=25 tbf1=5e-3 tbf2=4e-6 tbr1=1e-3 tbr2=2e-6 tnf1=5e-5 tnf2=-3e-7 tnr1=-1e-4 tnr2=1e-6 tne1=4e-4 tne2=1e-6 tnc1=-3e-4 tnc2=1e-6 tns1=2e-4 tns2=1e-6 tikf1=-5e-3 tikf2=2e-5 tikr1=-2e-3 tikr2=1e-5 tirb1=1e-3 tirb2=1e-6 trb1=2e-3 trb2=3e-6 trc1=-1e-3 trc2=2e-6 tre1=1.5e-3 tre2=1e-6 trm1=1e-3 trm2=2e-6 tvaf1=1e-3 tvaf2=1e-6 tvar1=-1e-3 tvar2=2e-6 tis1=1e-3 tis2=4e-12 tise1=1e-3 tisc1=1e-3 tiss1=1e-3)
.model dflt pnp(is=1e-16 bf=90 ise=1e-15 isc=1e-15 iss=1e-16)
vc1 c1 0 dc -2
vb1 b1 0 dc -0.6
vs1 s1 0 dc 0
q1 c1 b1 0 s1 std
vc2 c2 0 dc -2
vb2 b2 0 dc -0.8
vs2 s2 0 dc 0
q2 c2 b2 0 s2 std
vc3 c3 0 dc -0.05
vb3 b3 0 dc -0.75
vs3 s3 0 dc 0
q3 c3 b3 0 s3 std
vc4 c4 0 dc 1
vb4 b4 0 dc 0
vs4 s4 0 dc 0
q4 c4 b4 0 s4 std
vc5 c5 0 dc -1
vb5 b5 0 dc 0.5
vs5 s5 0 dc -1.8
q5 c5 b5 0 s5 std
vc6 c6 0 dc -2
vb6 b6 0 dc -0.6
vs6 s6 0 dc 0
q6 c6 b6 0 s6 coeff
vc7 c7 0 dc -2
vb7 b7 0 dc -0.8
vs7 s7 0 dc 0
q7 c7 b7 0 s7 coeff
vc8 c8 0 dc -0.05
vb8 b8 0 dc -0.75
vs8 s8 0 dc 0
q8 c8 b8 0 s8 coeff
vc9 c9 0 dc 1
vb9 b9 0 dc 0
vs9 s9 0 dc 0
q9 c9 b9 0 s9 coeff
vc10 c10 0 dc -1
vb10 b10 0 dc 0.5
vs10 s10 0 dc -1.8
q10 c10 b10 0 s10 coeff
vc11 c11 0 dc -2
vb11 b11 0 dc -0.6
vs11 s11 0 dc 0
q11 c11 b11 0 s11 dflt
vc12 c12 0 dc -2
vb12 b12 0 dc -0.8
vs12 s12 0 dc 0
q12 c12 b12 0 s12 dflt
vc13 c13 0 dc -0.05
vb13 b13 0 dc -0.75
vs13 s13 0 dc 0
q13 c13 b13 0 s13 dflt
vc14 c14 0 dc 1
vb14 b14 0 dc 0
vs14 s14 0 dc 0
q14 c14 b14 0 s14 dflt
vc15 c15 0 dc -1
vb15 b15 0 dc 0.5
vs15 s15 0 dc -1.8
q15 c15 b15 0 s15 dflt
vc16 c16 0 dc -2
vb16 b16 0 dc -0.75
vs16 s16 0 dc 0
q16 c16 b16 0 s16 std dtemp=30
vc17 c17 0 dc -2
vb17 b17 0 dc -0.75
vs17 s17 0 dc 0
q17 c17 b17 0 s17 coeff temp=85
.end
