* PNP at high injection, including temperature-dependent diffusion charge
* SPDX-License-Identifier: MIT
* freq: 1e7 1e8 5e8
.options reltol=1e-9 abstol=1e-18 vntol=1e-12 gmin=1e-30
.model m1 pnp(is=1e-15 bf=100 tf=1n ptf=0 ttf1=0.01 xtf=3 vtf=2 itf=0.1m vaf=20 var=30 ikf=0.1m br=2)
vc11 c11 0 dc -1 ac 0
vb11 b11 0 dc -0.65 ac 1
q11 c11 b11 0 m1 temp=27
vc12 c12 0 dc -1 ac 0
vb12 b12 0 dc -0.65 ac 1
q12 c12 b12 0 m1 temp=77
vc13 c13 0 dc -0.1 ac 1
vb13 b13 0 dc -0.65 ac 0
q13 c13 b13 0 m1 temp=77
vc14 c14 0 dc -0.1 ac 0
vb14 b14 0 dc -0.65 ac 1
q14 c14 b14 0 m1 temp=77
.model m2 pnp(is=1e-15 bf=100 tf=1n ptf=40 ttf1=0.01 xtf=3 vtf=2 itf=0.1m vaf=20 var=30 ikf=0.1m br=2)
vc21 c21 0 dc -1 ac 0
vb21 b21 0 dc -0.65 ac 1
q21 c21 b21 0 m2 temp=27
vc22 c22 0 dc -1 ac 0
vb22 b22 0 dc -0.65 ac 1
q22 c22 b22 0 m2 temp=77
vc23 c23 0 dc -0.1 ac 1
vb23 b23 0 dc -0.65 ac 0
q23 c23 b23 0 m2 temp=77
vc24 c24 0 dc -0.1 ac 0
vb24 b24 0 dc -0.65 ac 1
q24 c24 b24 0 m2 temp=77
.end
