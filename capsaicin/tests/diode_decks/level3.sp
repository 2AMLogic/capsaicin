* level 3: drawn geometry and the metal and polysilicon overlap capacitances
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.options tnom=30
.model geo d(level=3 js=1e-2 jsw=1e-9 cj=1e-3 cjsw=1e-10 rs=1e-9 xw=0.1u)
.model card d(level=3 js=1e-2 jsw=1e-9 cj=1e-3 w=2u l=3u)
.model ov d(level=3 is=1e-14 lm=2u wm=3u xm=0.5u xom=5000 lp=1u wp=4u xp=0.2u xoi=2000)
.model thick d(level=3 is=1e-14 lm=2u wm=3u)
v1 a1 0 dc -2 ac 1
d1 a1 0 geo w=2u l=3u
v2 a2 0 dc 0.1 ac 1
d2 a2 0 geo w=2u l=3u
v3 a3 0 dc 0.65 ac 1
d3 a3 0 geo w=2u l=3u
v4 a4 0 dc -2 ac 1
d4 a4 0 geo w=2u l=3u area=9 pj=9
v5 a5 0 dc 0.1 ac 1
d5 a5 0 geo w=2u l=3u area=9 pj=9
v6 a6 0 dc 0.65 ac 1
d6 a6 0 geo w=2u l=3u area=9 pj=9
v7 a7 0 dc -2 ac 1
d7 a7 0 geo area=2e-11 pj=1e-5 m=3
v8 a8 0 dc 0.1 ac 1
d8 a8 0 geo area=2e-11 pj=1e-5 m=3
v9 a9 0 dc 0.65 ac 1
d9 a9 0 geo area=2e-11 pj=1e-5 m=3
v10 a10 0 dc -2 ac 1
d10 a10 0 geo area=2e-11 pj=1e-5
v11 a11 0 dc 0.1 ac 1
d11 a11 0 geo area=2e-11 pj=1e-5
v12 a12 0 dc 0.65 ac 1
d12 a12 0 geo area=2e-11 pj=1e-5
v13 a13 0 dc -2 ac 1
d13 a13 0 card
v14 a14 0 dc 0.1 ac 1
d14 a14 0 card
v15 a15 0 dc 0.65 ac 1
d15 a15 0 card
v16 a16 0 dc -2 ac 1
d16 a16 0 card w=5u
v17 a17 0 dc 0.1 ac 1
d17 a17 0 card w=5u
v18 a18 0 dc 0.65 ac 1
d18 a18 0 card w=5u
v19 a19 0 dc -2 ac 1
d19 a19 0 ov
v20 a20 0 dc 0.1 ac 1
d20 a20 0 ov
v21 a21 0 dc 0.65 ac 1
d21 a21 0 ov
v22 a22 0 dc -2 ac 1
d22 a22 0 ov lm=4u wm=1u lp=2u wp=2u m=3 area=2
v23 a23 0 dc 0.1 ac 1
d23 a23 0 ov lm=4u wm=1u lp=2u wp=2u m=3 area=2
v24 a24 0 dc 0.65 ac 1
d24 a24 0 ov lm=4u wm=1u lp=2u wp=2u m=3 area=2
v25 a25 0 dc -2 ac 1
d25 a25 0 thick
v26 a26 0 dc 0.1 ac 1
d26 a26 0 thick
v27 a27 0 dc 0.65 ac 1
d27 a27 0 thick
.end
