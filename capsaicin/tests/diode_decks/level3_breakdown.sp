* level 3: the breakdown current scales with the area
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.model b d(level=3 is=1e-14 bv=5)
.model p d(level=3 is=1e-12 jsw=1e-12 bv=8 n=1.2 rs=3)
v1 a1 0 dc -4.5 ac 1
d1 a1 0 b area=3
v2 a2 0 dc -5 ac 1
d2 a2 0 b area=3
v3 a3 0 dc -5.2 ac 1
d3 a3 0 b area=3
v4 a4 0 dc -5 ac 1
d4 a4 0 b area=1e-2 m=4
v5 a5 0 dc -5.3 ac 1
d5 a5 0 b area=1e-2 m=4
v6 a6 0 dc -7.5 ac 1
d6 a6 0 p area=2 pj=3
v7 a7 0 dc -8 ac 1
d7 a7 0 p area=2 pj=3
v8 a8 0 dc -8.4 ac 1
d8 a8 0 p area=2 pj=3
.end
