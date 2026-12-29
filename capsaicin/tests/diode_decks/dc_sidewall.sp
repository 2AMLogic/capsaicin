* sidewall current: its own emission coefficient and knee, perimeter scaling
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.model own d(is=1e-14 jsw=3e-14 ns=1.3 ik=1e-3 ikp=1e-4)
.model shared d(is=1e-14 jsw=3e-14 n=1.2 ikp=1e-3)
.model card d(is=1e-14 jsw=1e-14 area=2 pj=5 rs=10)
v1 a1 0 dc -3 ac 1
d1 a1 0 own pj=2
v2 a2 0 dc -0.09 ac 1
d2 a2 0 own pj=2
v3 a3 0 dc 0.3 ac 1
d3 a3 0 own pj=2
v4 a4 0 dc 0.6 ac 1
d4 a4 0 own pj=2
v5 a5 0 dc 0.8 ac 1
d5 a5 0 own pj=2
v6 a6 0 dc -3 ac 1
d6 a6 0 own area=2 perim=5 m=3
v7 a7 0 dc -0.09 ac 1
d7 a7 0 own area=2 perim=5 m=3
v8 a8 0 dc 0.3 ac 1
d8 a8 0 own area=2 perim=5 m=3
v9 a9 0 dc 0.6 ac 1
d9 a9 0 own area=2 perim=5 m=3
v10 a10 0 dc 0.8 ac 1
d10 a10 0 own area=2 perim=5 m=3
v11 a11 0 dc -3 ac 1
d11 a11 0 shared pj=2
v12 a12 0 dc -0.09 ac 1
d12 a12 0 shared pj=2
v13 a13 0 dc 0.3 ac 1
d13 a13 0 shared pj=2
v14 a14 0 dc 0.6 ac 1
d14 a14 0 shared pj=2
v15 a15 0 dc 0.8 ac 1
d15 a15 0 shared pj=2
v16 a16 0 dc -3 ac 1
d16 a16 0 card
v17 a17 0 dc -0.09 ac 1
d17 a17 0 card
v18 a18 0 dc 0.3 ac 1
d18 a18 0 card
v19 a19 0 dc 0.6 ac 1
d19 a19 0 card
v20 a20 0 dc 0.8 ac 1
d20 a20 0 card
v21 a21 0 dc -3 ac 1
d21 a21 0 card area=1 pj=1
v22 a22 0 dc -0.09 ac 1
d22 a22 0 card area=1 pj=1
v23 a23 0 dc 0.3 ac 1
d23 a23 0 card area=1 pj=1
v24 a24 0 dc 0.6 ac 1
d24 a24 0 card area=1 pj=1
v25 a25 0 dc 0.8 ac 1
d25 a25 0 card area=1 pj=1
.end
