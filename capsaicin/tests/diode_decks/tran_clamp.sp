* breakdown clamp driven past bv in both directions
* SPDX-License-Identifier: MIT
.options reltol=1e-6 vntol=1e-9 abstol=1e-12
v1 in 0 dc 0 sin(0 9 1meg)
r1 in out 1k
c1 out 0 10p
d1 out 0 dm
d2 out 0 dm2 pj=2
.model dm d(is=1e-14 bv=6 ibv=1e-3 cjo=5p tt=1n)
.model dm2 d(is=1e-15 jsw=1e-14 ns=1.2 cjp=1p php=1 mjsw=0.5)
.tran 5n 3u 0 1n
.end
