* half-wave rectifier with series resistance, depletion and diffusion charge
* SPDX-License-Identifier: MIT
.options reltol=1e-6 vntol=1e-9 abstol=1e-12
v1 in 0 dc 0 sin(0 5 100k)
r1 out 0 1k
c1 out 0 20n
d1 in out dm
.model dm d(is=1e-14 rs=5 cjo=20p vj=0.7 m=0.4 tt=50n bv=50)
.tran 0.1u 20u 0 10n
.end
