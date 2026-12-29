* a diode switched off into an inductor-free RC: stored charge recovery and junction ringdown
* SPDX-License-Identifier: MIT
.options reltol=1e-6 vntol=1e-9 abstol=1e-12
v1 in 0 dc 2 pulse(2 -4 50n 2n 2n 300n 1u)
r1 in a 200
d1 a 0 dm area=2
c1 a 0 2p
.model dm d(is=1e-14 n=1.05 cjo=4p vj=0.75 m=0.45 cjp=1p php=0.75 mjsw=0.45 tt=20n ikf=50m)
.tran 1n 400n 0 0.1n
.end
