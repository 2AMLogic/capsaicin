* eg on a tlev = 2 card at 125 C: current and capacitance
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.temp 125
.model ma d(is=1e-14 cjo=2p vj=0.8 m=0.4 cjp=1p php=0.6 mjsw=0.3 jsw=2e-14 ns=1.2 tlev=2 eg=1.11)
.model mb d(is=1e-14 cjo=2p vj=0.8 m=0.4 cjp=1p php=0.6 mjsw=0.3 jsw=2e-14 ns=1.2 tlev=2 eg=0.9)
.model mc d(is=1e-14 cjo=2p vj=0.8 m=0.4 cjp=1p php=0.6 mjsw=0.3 jsw=2e-14 ns=1.2 tlev=2 eg=1.11 gap1=4.73e-4 gap2=1110)
.model md d(is=1e-14 cjo=2p vj=0.8 m=0.4 cjp=1p php=0.6 mjsw=0.3 jsw=2e-14 ns=1.2 tlev=2 eg=0.9 gap1=4.73e-4 gap2=1110)
.model me d(is=1e-14 cjo=2p vj=0.8 m=0.4 cjp=1p php=0.6 mjsw=0.3 jsw=2e-14 ns=1.2 tlev=2 eg=1.11 tnom=50 xti=2)
.model mf d(is=1e-14 cjo=2p vj=0.8 m=0.4 cjp=1p php=0.6 mjsw=0.3 jsw=2e-14 ns=1.2 tlev=2 eg=0.9 gap1=4.73e-4 gap2=1110 tnom=50)
.model mg d(is=1e-14 cjo=2p vj=0.8 m=0.4 cjp=1p php=0.6 mjsw=0.3 jsw=2e-14 ns=1.2 tlev=2 eg=0.9 tlevc=1 cta=1e-3 tpb=2e-3 tnom=50)
.model mh d(is=1e-14 cjo=2p vj=0.8 m=0.4 cjp=1p php=0.6 mjsw=0.3 jsw=2e-14 ns=1.2 tlev=2 eg=0.9 tnom=50 level=3)
.model mi d(is=1e-14 cjo=2p vj=0.8 m=0.4 cjp=1p php=0.6 mjsw=0.3 jsw=2e-14 ns=1.2 tlev=2 isr=1e-12 nr=2 eg=0.9)
.model mj d(is=1e-14 cjo=2p vj=0.8 m=0.4 cjp=1p php=0.6 mjsw=0.3 jsw=2e-14 ns=1.2 tlev=2 jtun=1e-12 jtunsw=2e-13 keg=1.3 eg=0.9 gap1=4.73e-4 gap2=1110 tnom=50)
v1 a1 0 dc -1 ac 1
d1 a1 0 ma pj=2
v2 a2 0 dc 0.3 ac 1
d2 a2 0 ma pj=2
v3 a3 0 dc 0.6 ac 1
d3 a3 0 ma pj=2
v4 a4 0 dc -1 ac 1
d4 a4 0 mb pj=2
v5 a5 0 dc 0.3 ac 1
d5 a5 0 mb pj=2
v6 a6 0 dc 0.6 ac 1
d6 a6 0 mb pj=2
v7 a7 0 dc -1 ac 1
d7 a7 0 mc pj=2
v8 a8 0 dc 0.3 ac 1
d8 a8 0 mc pj=2
v9 a9 0 dc 0.6 ac 1
d9 a9 0 mc pj=2
v10 a10 0 dc -1 ac 1
d10 a10 0 md pj=2
v11 a11 0 dc 0.3 ac 1
d11 a11 0 md pj=2
v12 a12 0 dc 0.6 ac 1
d12 a12 0 md pj=2
v13 a13 0 dc -1 ac 1
d13 a13 0 me pj=2
v14 a14 0 dc 0.3 ac 1
d14 a14 0 me pj=2
v15 a15 0 dc 0.6 ac 1
d15 a15 0 me pj=2
v16 a16 0 dc -1 ac 1
d16 a16 0 mf pj=2
v17 a17 0 dc 0.3 ac 1
d17 a17 0 mf pj=2
v18 a18 0 dc 0.6 ac 1
d18 a18 0 mf pj=2
v19 a19 0 dc -1 ac 1
d19 a19 0 mg pj=2
v20 a20 0 dc 0.3 ac 1
d20 a20 0 mg pj=2
v21 a21 0 dc 0.6 ac 1
d21 a21 0 mg pj=2
v22 a22 0 dc -1 ac 1
d22 a22 0 mh pj=2
v23 a23 0 dc 0.3 ac 1
d23 a23 0 mh pj=2
v24 a24 0 dc 0.6 ac 1
d24 a24 0 mh pj=2
v25 a25 0 dc -1 ac 1
d25 a25 0 mi pj=2 temp=125
v26 a26 0 dc 0.3 ac 1
d26 a26 0 mi pj=2 temp=125
v27 a27 0 dc 0.6 ac 1
d27 a27 0 mi pj=2 temp=125
v28 a28 0 dc -1 ac 1
d28 a28 0 mj pj=2
v29 a29 0 dc 0.3 ac 1
d29 a29 0 mj pj=2
v30 a30 0 dc 0.6 ac 1
d30 a30 0 mj pj=2
.end
