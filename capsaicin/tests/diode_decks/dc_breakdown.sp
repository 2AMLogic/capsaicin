* reverse breakdown: bv, ibv, nbv, the matching floor, reverse knee
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.model b d(is=1e-14 bv=5)
.model soft d(is=1e-14 vb=5 ib=1e-4 nz=2)
.model floor d(is=1e-14 bv=5 ibv=1e-13)
.model edge d(is=1e-14 bv=5 ibv=2.03e-12 nbv=2)
.model zero d(is=1e-14 bv=5 ibv=0)
.model knee d(is=1e-14 bv=5 ikr=1e-4)
.model res d(is=1e-14 bv=5 rs=50 n=1.2)
.model merged d(is=1e-14 jsw=3e-14 bv=5)
.model split d(is=1e-14 isw=3e-14 ns=1.4 bv=5)
.model deep d(is=1e-20 jsw=1e-9 ns=1 bv=5)
v1 a1 0 dc -4.2 ac 1
d1 a1 0 b
v2 a2 0 dc -4.35 ac 1
d2 a2 0 b
v3 a3 0 dc -4.5 ac 1
d3 a3 0 b
v4 a4 0 dc -4.8 ac 1
d4 a4 0 b
v5 a5 0 dc -5 ac 1
d5 a5 0 b
v6 a6 0 dc -5.1 ac 1
d6 a6 0 b
v7 a7 0 dc -5.2 ac 1
d7 a7 0 b
v8 a8 0 dc -4.5 ac 1
d8 a8 0 b area=3 m=2
v9 a9 0 dc -5.1 ac 1
d9 a9 0 b area=3 m=2
v10 a10 0 dc -4.2 ac 1
d10 a10 0 soft
v11 a11 0 dc -4.35 ac 1
d11 a11 0 soft
v12 a12 0 dc -4.5 ac 1
d12 a12 0 soft
v13 a13 0 dc -4.8 ac 1
d13 a13 0 soft
v14 a14 0 dc -5 ac 1
d14 a14 0 soft
v15 a15 0 dc -5.1 ac 1
d15 a15 0 soft
v16 a16 0 dc -5.2 ac 1
d16 a16 0 soft
v17 a17 0 dc -4.9 ac 1
d17 a17 0 floor
v18 a18 0 dc -5 ac 1
d18 a18 0 floor
v19 a19 0 dc -5.1 ac 1
d19 a19 0 floor
v20 a20 0 dc -4.9 ac 1
d20 a20 0 edge
v21 a21 0 dc -5 ac 1
d21 a21 0 edge
v22 a22 0 dc -5.1 ac 1
d22 a22 0 zero
v23 a23 0 dc -4.5 ac 1
d23 a23 0 knee
v24 a24 0 dc -5 ac 1
d24 a24 0 knee
v25 a25 0 dc -5.2 ac 1
d25 a25 0 knee
v26 a26 0 dc -4.5 ac 1
d26 a26 0 res m=2
v27 a27 0 dc -5 ac 1
d27 a27 0 res m=2
v28 a28 0 dc -5.5 ac 1
d28 a28 0 res m=2
v29 a29 0 dc -1 ac 1
d29 a29 0 merged pj=2
v30 a30 0 dc -4.5 ac 1
d30 a30 0 merged pj=2
v31 a31 0 dc -5.1 ac 1
d31 a31 0 merged pj=2
v32 a32 0 dc -1 ac 1
d32 a32 0 split pj=2
v33 a33 0 dc -4.5 ac 1
d33 a33 0 split pj=2
v34 a34 0 dc -5.1 ac 1
d34 a34 0 split pj=2
v35 a35 0 dc -1 ac 1
d35 a35 0 deep pj=1
v36 a36 0 dc -4.99 ac 1
d36 a36 0 deep pj=1
v37 a37 0 dc -5.1 ac 1
d37 a37 0 deep pj=1
.end
