* temperature laws at 125 C
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.temp 125
.model t0 d(is=1e-14 jsw=1e-14 ns=1.2 eg=1.05 xti=2 bv=5 tcv=1e-3 rs=20 trs=1e-3 trs2=1e-5)
.model t1 d(is=1e-14 bv=5 tbv1=1e-3 tlev=1 trs1=2e-3 rs=20)
.model t2 d(is=1e-14 tlev=2 gap1=4.73e-4 gap2=1110 bv=6 tcv=5e-4)
.model tn d(is=1e-14 tnom=50 rs=20 trs=1e-3 bv=5 tcv=1e-3 jsw=2e-14)
.model tr d(is=1e-14 tref=25 n=1.5)
v1 a1 0 dc -2 ac 1
d1 a1 0 t0 pj=2
v2 a2 0 dc 0.3 ac 1
d2 a2 0 t0 pj=2
v3 a3 0 dc 0.6 ac 1
d3 a3 0 t0 pj=2
v4 a4 0 dc 0.9 ac 1
d4 a4 0 t0 pj=2
v5 a5 0 dc -5.2 ac 1
d5 a5 0 t0 pj=2
v6 a6 0 dc -2 ac 1
d6 a6 0 t1
v7 a7 0 dc 0.3 ac 1
d7 a7 0 t1
v8 a8 0 dc 0.6 ac 1
d8 a8 0 t1
v9 a9 0 dc 0.9 ac 1
d9 a9 0 t1
v10 a10 0 dc -5.2 ac 1
d10 a10 0 t1
v11 a11 0 dc -2 ac 1
d11 a11 0 t2
v12 a12 0 dc 0.3 ac 1
d12 a12 0 t2
v13 a13 0 dc 0.6 ac 1
d13 a13 0 t2
v14 a14 0 dc 0.9 ac 1
d14 a14 0 t2
v15 a15 0 dc -5.2 ac 1
d15 a15 0 t2
v16 a16 0 dc -2 ac 1
d16 a16 0 tn pj=2
v17 a17 0 dc 0.3 ac 1
d17 a17 0 tn pj=2
v18 a18 0 dc 0.6 ac 1
d18 a18 0 tn pj=2
v19 a19 0 dc 0.9 ac 1
d19 a19 0 tn pj=2
v20 a20 0 dc -5.2 ac 1
d20 a20 0 tn pj=2
v21 a21 0 dc -2 ac 1
d21 a21 0 tr
v22 a22 0 dc 0.3 ac 1
d22 a22 0 tr
v23 a23 0 dc 0.6 ac 1
d23 a23 0 tr
v24 a24 0 dc 0.9 ac 1
d24 a24 0 tr
v25 a25 0 dc -5.2 ac 1
d25 a25 0 tr
v26 a26 0 dc 0.6 ac 1
d26 a26 0 t0 pj=2 temp=60
v27 a27 0 dc 0.6 ac 1
d27 a27 0 t0 pj=2 dtemp=-15
v28 a28 0 dc 0.6 ac 1
d28 a28 0 t0 temp=80 dtemp=10
.end
