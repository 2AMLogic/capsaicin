* recombination current: isr and nr, both levels, knees and temperatures
* SPDX-License-Identifier: MIT
* freq: 1e3 1e6 1e9
.options reltol=1e-9 abstol=1e-18 vntol=1e-12
.model r1 d(is=1e-14 isr=1e-11 kf=1e-20 af=1.3 cjo=1p tt=1n)
.model r3 d(level=3 is=1e-14 n=1.4 isr=3e-11 nr=2.6 vj=0.7 m=0.4 ikf=2e-6 ikr=5e-12 bv=6 ibv=1e-6)
.model rk3 d(level=3 is=1e-14 isr=1e-11 nr=2 vj=0.8 m=0.3 tlevc=1 tlev=1)
.model rs d(is=1e-14 jsw=2e-14 ns=1.2 isr=1e-11 vj=0.8 m=0.3 tlevc=1)
v1 a1 0 dc -5 ac 1
d1 a1 0 r1 area=1
v2 a2 0 dc -1 ac 1
d2 a2 0 r1 area=1
v3 a3 0 dc -0.05 ac 1
d3 a3 0 r1 area=1
v4 a4 0 dc 0 ac 1
d4 a4 0 r1 area=1
v5 a5 0 dc 0.05 ac 1
d5 a5 0 r1 area=1
v6 a6 0 dc 0.3 ac 1
d6 a6 0 r1 area=1
v7 a7 0 dc 0.6 ac 1
d7 a7 0 r1 area=1
v8 a8 0 dc -5 ac 1
d8 a8 0 r1 area=3 pj=7 temp=-40
v9 a9 0 dc -1 ac 1
d9 a9 0 r1 area=3 pj=7 temp=-40
v10 a10 0 dc -0.05 ac 1
d10 a10 0 r1 area=3 pj=7 temp=-40
v11 a11 0 dc 0 ac 1
d11 a11 0 r1 area=3 pj=7 temp=-40
v12 a12 0 dc 0.05 ac 1
d12 a12 0 r1 area=3 pj=7 temp=-40
v13 a13 0 dc 0.3 ac 1
d13 a13 0 r1 area=3 pj=7 temp=-40
v14 a14 0 dc 0.6 ac 1
d14 a14 0 r1 area=3 pj=7 temp=-40
v15 a15 0 dc -5 ac 1
d15 a15 0 r1 area=3 pj=7 temp=125
v16 a16 0 dc -1 ac 1
d16 a16 0 r1 area=3 pj=7 temp=125
v17 a17 0 dc -0.05 ac 1
d17 a17 0 r1 area=3 pj=7 temp=125
v18 a18 0 dc 0 ac 1
d18 a18 0 r1 area=3 pj=7 temp=125
v19 a19 0 dc 0.05 ac 1
d19 a19 0 r1 area=3 pj=7 temp=125
v20 a20 0 dc 0.3 ac 1
d20 a20 0 r1 area=3 pj=7 temp=125
v21 a21 0 dc 0.6 ac 1
d21 a21 0 r1 area=3 pj=7 temp=125
v22 a22 0 dc -5 ac 1
d22 a22 0 r1 area=3 pj=7
v23 a23 0 dc -1 ac 1
d23 a23 0 r1 area=3 pj=7
v24 a24 0 dc -0.05 ac 1
d24 a24 0 r1 area=3 pj=7
v25 a25 0 dc 0 ac 1
d25 a25 0 r1 area=3 pj=7
v26 a26 0 dc 0.05 ac 1
d26 a26 0 r1 area=3 pj=7
v27 a27 0 dc 0.3 ac 1
d27 a27 0 r1 area=3 pj=7
v28 a28 0 dc 0.6 ac 1
d28 a28 0 r1 area=3 pj=7
v29 a29 0 dc -5 ac 1
d29 a29 0 r3 area=2 pj=5
v30 a30 0 dc -1 ac 1
d30 a30 0 r3 area=2 pj=5
v31 a31 0 dc -0.05 ac 1
d31 a31 0 r3 area=2 pj=5
v32 a32 0 dc 0 ac 1
d32 a32 0 r3 area=2 pj=5
v33 a33 0 dc 0.05 ac 1
d33 a33 0 r3 area=2 pj=5
v34 a34 0 dc 0.3 ac 1
d34 a34 0 r3 area=2 pj=5
v35 a35 0 dc 0.6 ac 1
d35 a35 0 r3 area=2 pj=5
v36 a36 0 dc -5 ac 1
d36 a36 0 r3 area=2 pj=5 temp=-40
v37 a37 0 dc -1 ac 1
d37 a37 0 r3 area=2 pj=5 temp=-40
v38 a38 0 dc -0.05 ac 1
d38 a38 0 r3 area=2 pj=5 temp=-40
v39 a39 0 dc 0 ac 1
d39 a39 0 r3 area=2 pj=5 temp=-40
v40 a40 0 dc 0.05 ac 1
d40 a40 0 r3 area=2 pj=5 temp=-40
v41 a41 0 dc 0.3 ac 1
d41 a41 0 r3 area=2 pj=5 temp=-40
v42 a42 0 dc 0.6 ac 1
d42 a42 0 r3 area=2 pj=5 temp=-40
v43 a43 0 dc -5 ac 1
d43 a43 0 r3 area=2 pj=5 temp=125
v44 a44 0 dc -1 ac 1
d44 a44 0 r3 area=2 pj=5 temp=125
v45 a45 0 dc -0.05 ac 1
d45 a45 0 r3 area=2 pj=5 temp=125
v46 a46 0 dc 0 ac 1
d46 a46 0 r3 area=2 pj=5 temp=125
v47 a47 0 dc 0.05 ac 1
d47 a47 0 r3 area=2 pj=5 temp=125
v48 a48 0 dc 0.3 ac 1
d48 a48 0 r3 area=2 pj=5 temp=125
v49 a49 0 dc 0.6 ac 1
d49 a49 0 r3 area=2 pj=5 temp=125
v50 a50 0 dc -5 ac 1
d50 a50 0 rk3 area=4 temp=-40
v51 a51 0 dc -1 ac 1
d51 a51 0 rk3 area=4 temp=-40
v52 a52 0 dc -0.05 ac 1
d52 a52 0 rk3 area=4 temp=-40
v53 a53 0 dc 0 ac 1
d53 a53 0 rk3 area=4 temp=-40
v54 a54 0 dc 0.05 ac 1
d54 a54 0 rk3 area=4 temp=-40
v55 a55 0 dc 0.3 ac 1
d55 a55 0 rk3 area=4 temp=-40
v56 a56 0 dc 0.6 ac 1
d56 a56 0 rk3 area=4 temp=-40
v57 a57 0 dc -5 ac 1
d57 a57 0 rk3 area=4 temp=125 m=2
v58 a58 0 dc -1 ac 1
d58 a58 0 rk3 area=4 temp=125 m=2
v59 a59 0 dc -0.05 ac 1
d59 a59 0 rk3 area=4 temp=125 m=2
v60 a60 0 dc 0 ac 1
d60 a60 0 rk3 area=4 temp=125 m=2
v61 a61 0 dc 0.05 ac 1
d61 a61 0 rk3 area=4 temp=125 m=2
v62 a62 0 dc 0.3 ac 1
d62 a62 0 rk3 area=4 temp=125 m=2
v63 a63 0 dc 0.6 ac 1
d63 a63 0 rk3 area=4 temp=125 m=2
v64 a64 0 dc -1 ac 1
d64 a64 0 rs area=1 pj=6
v65 a65 0 dc 0.3 ac 1
d65 a65 0 rs area=1 pj=6
v66 a66 0 dc 0.6 ac 1
d66 a66 0 rs area=1 pj=6
.end
