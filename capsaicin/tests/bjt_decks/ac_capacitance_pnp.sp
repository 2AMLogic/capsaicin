* pnp: capacitance in the four regions
* SPDX-License-Identifier: MIT
* freq: 1e3 1e7 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12 gmin=1e-30
.model charge pnp(is=2e-16 bf=120 vaf=60 var=18 ikf=4e-3 ise=8e-15 ne=1.6 br=4 isc=3e-15 nc=1.3 rb=120 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 fc=0.5 tf=8e-11 xtf=4 vtf=3 itf=6e-3 tr=5e-9)
.model noxtf pnp(is=2e-16 bf=120 vaf=60 var=18 ikf=4e-3 ise=8e-15 ne=1.6 br=4 isc=3e-15 nc=1.3 rb=120 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 fc=0.5 tf=8e-11 xtf=0 vtf=3 itf=6e-3 tr=5e-9)
.model noitf pnp(is=2e-16 bf=120 vaf=60 var=18 ikf=4e-3 ise=8e-15 ne=1.6 br=4 isc=3e-15 nc=1.3 rb=120 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 fc=0.5 tf=8e-11 xtf=4 vtf=0 itf=0 tr=5e-9)
.model lateral pnp(is=2e-16 bf=120 vaf=60 var=18 ikf=4e-3 ise=8e-15 ne=1.6 br=4 isc=3e-15 nc=1.3 rb=120 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 fc=0.5 tf=8e-11 xtf=4 vtf=3 itf=6e-3 tr=5e-9 subs=-1)
.model vertical pnp(is=2e-16 bf=120 vaf=60 var=18 ikf=4e-3 ise=8e-15 ne=1.6 br=4 isc=3e-15 nc=1.3 rb=120 re=2 rc=25 iss=5e-16 cje=1.2e-13 vje=0.72 mje=0.34 cjc=9e-14 vjc=0.58 mjc=0.31 xcjc=0.6 cjs=2e-13 vjs=0.53 mjs=0.42 fc=0.5 tf=8e-11 xtf=4 vtf=3 itf=6e-3 tr=5e-9 subs=1)
vc1 c1 0 dc -3 ac 1
vb1 b1 0 dc -0.78 ac 0
vs1 s1 0 dc -1.78 ac 0
q1 c1 b1 0 s1 charge
vc2 c2 0 dc -3 ac 0
vb2 b2 0 dc -0.78 ac 1
vs2 s2 0 dc -1.78 ac 0
q2 c2 b2 0 s2 charge
vc3 c3 0 dc -3 ac 0
vb3 b3 0 dc -0.78 ac 0
vs3 s3 0 dc -1.78 ac 1
q3 c3 b3 0 s3 charge
vc4 c4 0 dc -0.05 ac 1
vb4 b4 0 dc -0.8 ac 0
vs4 s4 0 dc -1.8 ac 0
q4 c4 b4 0 s4 charge
vc5 c5 0 dc -0.05 ac 0
vb5 b5 0 dc -0.8 ac 1
vs5 s5 0 dc -1.8 ac 0
q5 c5 b5 0 s5 charge
vc6 c6 0 dc -0.05 ac 0
vb6 b6 0 dc -0.8 ac 0
vs6 s6 0 dc -1.8 ac 1
q6 c6 b6 0 s6 charge
vc7 c7 0 dc 2 ac 1
vb7 b7 0 dc -0 ac 0
vs7 s7 0 dc -1 ac 0
q7 c7 b7 0 s7 charge
vc8 c8 0 dc 2 ac 0
vb8 b8 0 dc -0 ac 1
vs8 s8 0 dc -1 ac 0
q8 c8 b8 0 s8 charge
vc9 c9 0 dc 2 ac 0
vb9 b9 0 dc -0 ac 0
vs9 s9 0 dc -1 ac 1
q9 c9 b9 0 s9 charge
vc10 c10 0 dc -3 ac 1
vb10 b10 0 dc 1 ac 0
vs10 s10 0 dc -1 ac 0
q10 c10 b10 0 s10 charge
vc11 c11 0 dc -3 ac 0
vb11 b11 0 dc 1 ac 1
vs11 s11 0 dc -1 ac 0
q11 c11 b11 0 s11 charge
vc12 c12 0 dc -3 ac 0
vb12 b12 0 dc 1 ac 0
vs12 s12 0 dc -1 ac 1
q12 c12 b12 0 s12 charge
vc13 c13 0 dc -3 ac 1
vb13 b13 0 dc -0.78 ac 0
vs13 s13 0 dc -1.78 ac 0
q13 c13 b13 0 s13 noxtf
vc14 c14 0 dc -3 ac 0
vb14 b14 0 dc -0.78 ac 1
vs14 s14 0 dc -1.78 ac 0
q14 c14 b14 0 s14 noxtf
vc15 c15 0 dc -3 ac 0
vb15 b15 0 dc -0.78 ac 0
vs15 s15 0 dc -1.78 ac 1
q15 c15 b15 0 s15 noxtf
vc16 c16 0 dc -0.05 ac 1
vb16 b16 0 dc -0.8 ac 0
vs16 s16 0 dc -1.8 ac 0
q16 c16 b16 0 s16 noxtf
vc17 c17 0 dc -0.05 ac 0
vb17 b17 0 dc -0.8 ac 1
vs17 s17 0 dc -1.8 ac 0
q17 c17 b17 0 s17 noxtf
vc18 c18 0 dc -0.05 ac 0
vb18 b18 0 dc -0.8 ac 0
vs18 s18 0 dc -1.8 ac 1
q18 c18 b18 0 s18 noxtf
vc19 c19 0 dc 2 ac 1
vb19 b19 0 dc -0 ac 0
vs19 s19 0 dc -1 ac 0
q19 c19 b19 0 s19 noxtf
vc20 c20 0 dc 2 ac 0
vb20 b20 0 dc -0 ac 1
vs20 s20 0 dc -1 ac 0
q20 c20 b20 0 s20 noxtf
vc21 c21 0 dc 2 ac 0
vb21 b21 0 dc -0 ac 0
vs21 s21 0 dc -1 ac 1
q21 c21 b21 0 s21 noxtf
vc22 c22 0 dc -3 ac 1
vb22 b22 0 dc 1 ac 0
vs22 s22 0 dc -1 ac 0
q22 c22 b22 0 s22 noxtf
vc23 c23 0 dc -3 ac 0
vb23 b23 0 dc 1 ac 1
vs23 s23 0 dc -1 ac 0
q23 c23 b23 0 s23 noxtf
vc24 c24 0 dc -3 ac 0
vb24 b24 0 dc 1 ac 0
vs24 s24 0 dc -1 ac 1
q24 c24 b24 0 s24 noxtf
vc25 c25 0 dc -3 ac 1
vb25 b25 0 dc -0.78 ac 0
vs25 s25 0 dc -1.78 ac 0
q25 c25 b25 0 s25 noitf
vc26 c26 0 dc -3 ac 0
vb26 b26 0 dc -0.78 ac 1
vs26 s26 0 dc -1.78 ac 0
q26 c26 b26 0 s26 noitf
vc27 c27 0 dc -3 ac 0
vb27 b27 0 dc -0.78 ac 0
vs27 s27 0 dc -1.78 ac 1
q27 c27 b27 0 s27 noitf
vc28 c28 0 dc -0.05 ac 1
vb28 b28 0 dc -0.8 ac 0
vs28 s28 0 dc -1.8 ac 0
q28 c28 b28 0 s28 noitf
vc29 c29 0 dc -0.05 ac 0
vb29 b29 0 dc -0.8 ac 1
vs29 s29 0 dc -1.8 ac 0
q29 c29 b29 0 s29 noitf
vc30 c30 0 dc -0.05 ac 0
vb30 b30 0 dc -0.8 ac 0
vs30 s30 0 dc -1.8 ac 1
q30 c30 b30 0 s30 noitf
vc31 c31 0 dc 2 ac 1
vb31 b31 0 dc -0 ac 0
vs31 s31 0 dc -1 ac 0
q31 c31 b31 0 s31 noitf
vc32 c32 0 dc 2 ac 0
vb32 b32 0 dc -0 ac 1
vs32 s32 0 dc -1 ac 0
q32 c32 b32 0 s32 noitf
vc33 c33 0 dc 2 ac 0
vb33 b33 0 dc -0 ac 0
vs33 s33 0 dc -1 ac 1
q33 c33 b33 0 s33 noitf
vc34 c34 0 dc -3 ac 1
vb34 b34 0 dc 1 ac 0
vs34 s34 0 dc -1 ac 0
q34 c34 b34 0 s34 noitf
vc35 c35 0 dc -3 ac 0
vb35 b35 0 dc 1 ac 1
vs35 s35 0 dc -1 ac 0
q35 c35 b35 0 s35 noitf
vc36 c36 0 dc -3 ac 0
vb36 b36 0 dc 1 ac 0
vs36 s36 0 dc -1 ac 1
q36 c36 b36 0 s36 noitf
vc37 c37 0 dc -3 ac 1
vb37 b37 0 dc -0.78 ac 0
vs37 s37 0 dc -1.78 ac 0
q37 c37 b37 0 s37 lateral
vc38 c38 0 dc -3 ac 0
vb38 b38 0 dc -0.78 ac 1
vs38 s38 0 dc -1.78 ac 0
q38 c38 b38 0 s38 lateral
vc39 c39 0 dc -3 ac 0
vb39 b39 0 dc -0.78 ac 0
vs39 s39 0 dc -1.78 ac 1
q39 c39 b39 0 s39 lateral
vc40 c40 0 dc -0.05 ac 1
vb40 b40 0 dc -0.8 ac 0
vs40 s40 0 dc -1.8 ac 0
q40 c40 b40 0 s40 lateral
vc41 c41 0 dc -0.05 ac 0
vb41 b41 0 dc -0.8 ac 1
vs41 s41 0 dc -1.8 ac 0
q41 c41 b41 0 s41 lateral
vc42 c42 0 dc -0.05 ac 0
vb42 b42 0 dc -0.8 ac 0
vs42 s42 0 dc -1.8 ac 1
q42 c42 b42 0 s42 lateral
vc43 c43 0 dc 2 ac 1
vb43 b43 0 dc -0 ac 0
vs43 s43 0 dc -1 ac 0
q43 c43 b43 0 s43 lateral
vc44 c44 0 dc 2 ac 0
vb44 b44 0 dc -0 ac 1
vs44 s44 0 dc -1 ac 0
q44 c44 b44 0 s44 lateral
vc45 c45 0 dc 2 ac 0
vb45 b45 0 dc -0 ac 0
vs45 s45 0 dc -1 ac 1
q45 c45 b45 0 s45 lateral
vc46 c46 0 dc -3 ac 1
vb46 b46 0 dc 1 ac 0
vs46 s46 0 dc -1 ac 0
q46 c46 b46 0 s46 lateral
vc47 c47 0 dc -3 ac 0
vb47 b47 0 dc 1 ac 1
vs47 s47 0 dc -1 ac 0
q47 c47 b47 0 s47 lateral
vc48 c48 0 dc -3 ac 0
vb48 b48 0 dc 1 ac 0
vs48 s48 0 dc -1 ac 1
q48 c48 b48 0 s48 lateral
vc49 c49 0 dc -3 ac 1
vb49 b49 0 dc -0.78 ac 0
vs49 s49 0 dc 1 ac 0
q49 c49 b49 0 s49 vertical
vc50 c50 0 dc -3 ac 0
vb50 b50 0 dc -0.78 ac 1
vs50 s50 0 dc 1 ac 0
q50 c50 b50 0 s50 vertical
vc51 c51 0 dc -3 ac 0
vb51 b51 0 dc -0.78 ac 0
vs51 s51 0 dc 1 ac 1
q51 c51 b51 0 s51 vertical
vc52 c52 0 dc -0.05 ac 1
vb52 b52 0 dc -0.8 ac 0
vs52 s52 0 dc 1 ac 0
q52 c52 b52 0 s52 vertical
vc53 c53 0 dc -0.05 ac 0
vb53 b53 0 dc -0.8 ac 1
vs53 s53 0 dc 1 ac 0
q53 c53 b53 0 s53 vertical
vc54 c54 0 dc -0.05 ac 0
vb54 b54 0 dc -0.8 ac 0
vs54 s54 0 dc 1 ac 1
q54 c54 b54 0 s54 vertical
vc55 c55 0 dc 2 ac 1
vb55 b55 0 dc -0 ac 0
vs55 s55 0 dc 3 ac 0
q55 c55 b55 0 s55 vertical
vc56 c56 0 dc 2 ac 0
vb56 b56 0 dc -0 ac 1
vs56 s56 0 dc 3 ac 0
q56 c56 b56 0 s56 vertical
vc57 c57 0 dc 2 ac 0
vb57 b57 0 dc -0 ac 0
vs57 s57 0 dc 3 ac 1
q57 c57 b57 0 s57 vertical
vc58 c58 0 dc -3 ac 1
vb58 b58 0 dc 1 ac 0
vs58 s58 0 dc 1 ac 0
q58 c58 b58 0 s58 vertical
vc59 c59 0 dc -3 ac 0
vb59 b59 0 dc 1 ac 1
vs59 s59 0 dc 1 ac 0
q59 c59 b59 0 s59 vertical
vc60 c60 0 dc -3 ac 0
vb60 b60 0 dc 1 ac 0
vs60 s60 0 dc 1 ac 1
q60 c60 b60 0 s60 vertical
vc61 c61 0 dc -3 ac 1
vb61 b61 0 dc -0.78 ac 0
vs61 s61 0 dc -1.78 ac 0
q61 c61 b61 0 s61 charge area=2 areab=3 areac=4 m=2
vc62 c62 0 dc -3 ac 0
vb62 b62 0 dc -0.78 ac 1
vs62 s62 0 dc -1.78 ac 0
q62 c62 b62 0 s62 charge area=2 areab=3 areac=4 m=2
vc63 c63 0 dc -3 ac 0
vb63 b63 0 dc -0.78 ac 0
vs63 s63 0 dc -1.78 ac 1
q63 c63 b63 0 s63 charge area=2 areab=3 areac=4 m=2
.end
