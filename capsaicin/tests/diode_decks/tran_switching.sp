* switching with recombination and tunnelling active
* SPDX-License-Identifier: MIT
.options reltol=1e-6 vntol=1e-9 abstol=1e-12
v1 in 0 dc 0 pulse(-4 3 20n 5n 5n 200n 500n)
r1 in a 1k
d1 a 0 dr area=2 pj=3
r2 in b 1k
d2 b 0 dt area=2 pj=3
.model dr d(is=1e-14 isr=1e-9 nr=2 vj=0.7 m=0.4 cjo=2p tt=20n ikf=2m)
.model dt d(level=3 is=1e-14 jtun=1e-6 jtunsw=1e-6 ntun=20 cjo=2p cjp=1p mjsw=0.5 tt=20n rs=5)
.tran 2n 600n 0 0.5n
.end
