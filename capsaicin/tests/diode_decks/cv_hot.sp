* depletion and diffusion capacitance at 125 C
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e8 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.temp 125
.model c0 d(is=1e-14 cjo=2p vj=0.8 m=0.4 fc=0.5 cjp=1p php=0.6 mjsw=0.3 fcs=0.4 tt=5n tm1=2e-3 tm2=1e-5 ttt1=1e-3 ttt2=1e-5 ik=1e-2)
.model c1 d(is=1e-14 cj0=2p pb=0.7 mj=0.35 cjsw=1p vjsw=0.5 mjsw=0.2 tlevc=1 ctc=1e-3 ctp=5e-4 tpb=2e-3 tphp=1e-3 rs=15)
.model cg d(is=1e-14 cj=2p cjp=1p tlev=2 gap1=4.73e-4 gap2=1110 tnom=50)
.model cn d(is=1e-14 cjo=2p cjp=1p tnom=25 cta=1e-3 tpb=1e-3)
.model cb d(is=1e-14 cjo=1p bv=5 tt=1n jsw=1e-14)
v1 a1 0 dc -5 ac 1
d1 a1 0 c0 pj=2
v2 a2 0 dc -1 ac 1
d2 a2 0 c0 pj=2
v3 a3 0 dc 0 ac 1
d3 a3 0 c0 pj=2
v4 a4 0 dc 0.1 ac 1
d4 a4 0 c0 pj=2
v5 a5 0 dc 0.3 ac 1
d5 a5 0 c0 pj=2
v6 a6 0 dc 0.55 ac 1
d6 a6 0 c0 pj=2
v7 a7 0 dc 0.7 ac 1
d7 a7 0 c0 pj=2
v8 a8 0 dc -1 ac 1
d8 a8 0 c0 area=3 pj=2 m=2
v9 a9 0 dc 0.55 ac 1
d9 a9 0 c0 area=3 pj=2 m=2
v10 a10 0 dc -5 ac 1
d10 a10 0 c1 pj=2
v11 a11 0 dc -1 ac 1
d11 a11 0 c1 pj=2
v12 a12 0 dc 0 ac 1
d12 a12 0 c1 pj=2
v13 a13 0 dc 0.1 ac 1
d13 a13 0 c1 pj=2
v14 a14 0 dc 0.3 ac 1
d14 a14 0 c1 pj=2
v15 a15 0 dc 0.55 ac 1
d15 a15 0 c1 pj=2
v16 a16 0 dc 0.7 ac 1
d16 a16 0 c1 pj=2
v17 a17 0 dc -5 ac 1
d17 a17 0 cg pj=1
v18 a18 0 dc -1 ac 1
d18 a18 0 cg pj=1
v19 a19 0 dc 0 ac 1
d19 a19 0 cg pj=1
v20 a20 0 dc 0.1 ac 1
d20 a20 0 cg pj=1
v21 a21 0 dc 0.3 ac 1
d21 a21 0 cg pj=1
v22 a22 0 dc 0.55 ac 1
d22 a22 0 cg pj=1
v23 a23 0 dc 0.7 ac 1
d23 a23 0 cg pj=1
v24 a24 0 dc -5 ac 1
d24 a24 0 cn pj=1
v25 a25 0 dc -1 ac 1
d25 a25 0 cn pj=1
v26 a26 0 dc 0 ac 1
d26 a26 0 cn pj=1
v27 a27 0 dc 0.1 ac 1
d27 a27 0 cn pj=1
v28 a28 0 dc 0.3 ac 1
d28 a28 0 cn pj=1
v29 a29 0 dc 0.55 ac 1
d29 a29 0 cn pj=1
v30 a30 0 dc 0.7 ac 1
d30 a30 0 cn pj=1
v31 a31 0 dc -5.1 ac 1
d31 a31 0 cb pj=1
v32 a32 0 dc -4 ac 1
d32 a32 0 cb pj=1
v33 a33 0 dc 0.6 ac 1
d33 a33 0 cb pj=1
.end
